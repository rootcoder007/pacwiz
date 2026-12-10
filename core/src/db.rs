//! Databases, read-only. Each through its own driver, run as Python in the lab, in the sandbox, after
//! the install step has put that driver into the lab:
//!
//! | target | driver | how nothing changes |
//! |---|---|---|
//! | .sqlite .db file | sqlite3 (Python's own) | opened mode=ro |
//! | postgres:// | psycopg | a read-only transaction, rolled back |
//! | mysql:// mariadb:// | PyMySQL | START TRANSACTION READ ONLY, rolled back |
//! | mssql:// | pymssql | a transaction, rolled back |
//! | oracle:// | python-oracledb (thin) | SET TRANSACTION READ ONLY, rolled back |
//! | clickhouse:// | clickhouse-connect | the readonly=1 setting |
//! | mongodb:// mongodb+srv:// | pymongo | find and aggregate only; $out and $merge refused |
//! | redis:// rediss:// | redis | read commands only |
//! | .duckdb file, .parquet .csv .json | duckdb | read_only attach, or a view |
//! | lmdb:// s3:// mem:// ... | arcticdb | read calls only |
//!
//! DuckDB is the fallback for PostgreSQL and MySQL/MariaDB: when their driver cannot be installed
//! (no wheel for this system), DuckDB's own postgres or mysql extension reads them, attached
//! read-only. The model gets this as the `db` tool, people as `pacwiz db`.

use crate::lab::Lab;
use serde_json::json;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Sqlite,
    Duckdb,
    Postgres,
    Mysql,
    Mssql,
    Oracle,
    Clickhouse,
    Mongo,
    Redis,
    /// Parquet, CSV, JSON: one file or a glob, read as the view `data`
    File,
    Arctic,
}

const SCHEMES: [(&str, Kind); 15] = [
    ("postgres://", Kind::Postgres),
    ("postgresql://", Kind::Postgres),
    ("mysql://", Kind::Mysql),
    ("mariadb://", Kind::Mysql),
    ("mssql://", Kind::Mssql),
    ("sqlserver://", Kind::Mssql),
    ("oracle://", Kind::Oracle),
    ("clickhouse://", Kind::Clickhouse),
    ("mongodb://", Kind::Mongo),
    ("mongodb+srv://", Kind::Mongo),
    ("redis://", Kind::Redis),
    ("rediss://", Kind::Redis),
    ("lmdb://", Kind::Arctic),
    ("s3://", Kind::Arctic),
    ("mem://", Kind::Arctic),
];

pub fn kind(t: &str) -> Result<Kind, String> {
    let l = t.to_ascii_lowercase();
    if let Some((_, k)) = SCHEMES.iter().find(|(p, _)| l.starts_with(p)) {
        return Ok(*k);
    }
    let ends = |es: &[&str]| es.iter().any(|e| l.ends_with(e));
    Ok(
        if ["s3s://", "azure://", "gcpxml://"]
            .iter()
            .any(|p| l.starts_with(p))
        {
            Kind::Arctic
        } else if ends(&[".duckdb", ".ddb"]) {
            Kind::Duckdb
        } else if ends(&[".sqlite", ".sqlite3", ".db", ".db3"]) {
            Kind::Sqlite
        } else if ends(&[".parquet", ".csv", ".tsv", ".json", ".jsonl", ".ndjson"]) {
            Kind::File
        } else {
            return Err(format!(
            "{t:?}: not a database pacwiz knows. A file (.sqlite, .db, .duckdb, .parquet, .csv, .json), a URL \
             (postgres://, mysql://, mariadb://, mssql://, oracle://, clickhouse://, mongodb://, redis://) \
             or an ArcticDB URI (lmdb://PATH, s3://..., mem://)"
        ));
        },
    )
}

/// The driver a target needs in the lab: (PyPI requirement, module to import); none for SQLite.
pub fn needs(k: Kind) -> Option<(&'static str, &'static str)> {
    Some(match k {
        Kind::Sqlite => return None,
        Kind::Postgres => ("psycopg[binary]", "psycopg"),
        Kind::Mysql => ("pymysql", "pymysql"),
        Kind::Mssql => ("pymssql", "pymssql"),
        Kind::Oracle => ("oracledb", "oracledb"),
        Kind::Clickhouse => ("clickhouse-connect", "clickhouse_connect"),
        Kind::Mongo => ("pymongo", "pymongo"),
        Kind::Redis => ("redis", "redis"),
        Kind::Arctic => ("arcticdb", "arcticdb"),
        Kind::Duckdb | Kind::File => ("duckdb", "duckdb"),
    })
}

/// How the query is answered: the database's own driver, or DuckDB standing in for it.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Via {
    Driver,
    /// why the driver would not install
    Duckdb(String),
}

/// The Python that answers `action` (list, schema, query, symbols, read) on `target`; `ext` is
/// where DuckDB finds its extensions (empty: its default).
pub fn code(target: &str, action: &str, arg: &str, via: &Via, ext: &str) -> Result<String, String> {
    let k = kind(target)?;
    if !matches!(action, "list" | "schema" | "query" | "symbols" | "read") {
        return Err(format!(
            "{action:?}: the actions are list, schema, query, symbols and read (ArcticDB)"
        ));
    }
    // JSON string literals are Python string literals: the arguments are data, never code
    // EXT too: an environment variable would be the whole process's, and subtasks run labs at
    // the same time
    let mut s = format!(
        "T, A, X, KIND, EXT = {}, {}, {}, {}, {}\nLIMIT = 50\n",
        json!(target),
        json!(action),
        json!(arg),
        json!(format!("{k:?}").to_lowercase()),
        json!(ext)
    );
    s += SHOW;
    let not_here = "if A not in ('list', 'schema', 'query'):\n    raise SystemExit(f'{A} is for ArcticDB; here: list, schema TABLE, query SQL')\n";
    s += &match (k, via) {
        (Kind::Postgres | Kind::Mysql, Via::Duckdb(_)) => format!("{not_here}{DUCK}"),
        (Kind::Duckdb | Kind::File, _) => format!("{not_here}{DUCK}"),
        (Kind::Sqlite, _) => format!("{not_here}{SQLITE}"),
        (Kind::Postgres, _) => format!("{not_here}{POSTGRES}{SQL}"),
        (Kind::Mysql, _) => format!("{not_here}{MYSQL}{SQL}"),
        (Kind::Mssql, _) => format!("{not_here}{MSSQL}{SQL}"),
        (Kind::Oracle, _) => format!("{not_here}{ORACLE}{SQL}"),
        (Kind::Clickhouse, _) => format!("{not_here}{CLICKHOUSE}"),
        (Kind::Mongo, _) => format!("{not_here}{MONGO}"),
        (Kind::Redis, _) => format!("{not_here}{REDIS}"),
        (Kind::Arctic, _) => ARCTIC.to_string(),
    };
    Ok(s)
}

/// Rows, at most LIMIT, tab-separated under their column names.
const SHOW: &str = r#"
def table(names, rows):
    rows = list(rows)
    print("\t".join(names))
    for r in rows[:LIMIT]:
        print("\t".join("" if v is None else str(v) for v in r))
    if len(rows) > LIMIT:
        print(f"... more rows (first {LIMIT} shown)")
def show(cur):
    if cur.description is None:
        print("done"); return
    table([d[0] for d in cur.description], cur.fetchmany(LIMIT + 1))
import urllib.parse as up
U = up.urlparse(T)
import re as _re
def code_only(sql, names=False, esc=None):
    """The SQL with comments and quoted text blanked, so what is left is what runs. With names,
    quoted identifiers ("x", `x`, [x]) are kept, unquoted: select "dblink_exec"(...) calls
    dblink_exec all the same. esc None: T-SQL and standard quoting, no backslash escapes. "e":
    PostgreSQL and DuckDB (backslash escapes in E'...', $tag$...$tag$ strings, no [x]). "mysql":
    backslash escapes in every string, # comments, -- only before a space, /*! ... */ runs.
    "oracle": q'[...]' strings."""
    out, i, n = [], 0, len(sql)
    word = lambda k: k >= 0 and (sql[k].isalnum() or sql[k] in "_$")
    quotes = {None: "'\"[`", "e": "'\"", "mysql": "'\"`", "oracle": "'\"[`"}[esc]
    while i < n:
        if sql.startswith("--", i) and not (esc == "mysql" and i + 2 < n and not sql[i + 2].isspace()):
            j = sql.find("\n", i); i = n if j < 0 else j; out.append(" "); continue
        if esc == "mysql" and sql[i] == '#':
            j = sql.find("\n", i); i = n if j < 0 else j; out.append(" "); continue
        if esc == "mysql" and sql.startswith(("/*!", "/*M!"), i):
            # MySQL and MariaDB run what is inside
            i = sql.index("!", i) + 1; out.append(" "); continue
        if sql.startswith("/*", i):
            j = sql.find("*/", i + 2); i = n if j < 0 else j + 2; out.append(" "); continue
        c = sql[i]
        if esc == "e" and c == "$" and not word(i - 1):
            m = _re.match(r"\$([a-z_][a-z0-9_]*)?\$", sql[i:], _re.I)
            if m:
                j = sql.find(m.group(0), i + len(m.group(0)))
                i = n if j < 0 else j + len(m.group(0)); out.append(" x "); continue
        if esc == "oracle" and c in "qQ" and sql[i + 1:i + 2] == "'" and i + 2 < n and not word(i - 1):
            d = sql[i + 2]
            j = sql.find({"[": "]", "(": ")", "{": "}", "<": ">"}.get(d, d) + "'", i + 3)
            # the q stays a word, as in the plain reading
            i = n if j < 0 else j + 2; out.append(f" {c} x "); continue
        if c in quotes:
            close = "]" if c == "[" else c
            bs = (esc == "mysql" and c in "'\"") or (esc == "e" and c == "'" and i > 0
                                                    and sql[i - 1] in "eE" and not word(i - 2))
            j = i + 1
            while j < n:
                if bs and sql[j] == "\\":
                    j += 2; continue
                if sql[j] == close:
                    if j + 1 < n and sql[j + 1] == close:
                        j += 2; continue
                    break
                j += 1
            keep = names and c != "'"
            out.append(" " + sql[i + 1:j].replace(close * 2, close) + " " if keep else " x ")
            i = j + 1; continue
        out.append(c); i += 1
    return "".join(out)
def one_read(sql, kind, duck=False):
    """Refuse what could write or run more than one statement; the transaction is read-only
    where the database has that, and rolled back everywhere. duck: DuckDB runs it (its own
    files, data files, or PostgreSQL and MySQL through its extensions)."""
    # U&"d\0062link_exec" names dblink_exec in escapes no scan here reads
    if _re.search(r'u&"', sql, _re.I):
        raise SystemExit('this tool reads: U&"..." names are not taken; write the name plainly')
    esc = "e" if duck else {"postgres": "e", "mysql": "mysql", "oracle": "oracle"}.get(kind)
    def code_only_(s, names=False):
        return code_only(s, names, esc)
    # fail closed: when this database's quoting and the plain reading see different names, one of
    # them hides something (E'\'', a backslash in a MySQL string, $$'$$)
    if esc and any(set(_re.findall(r"[a-z_][a-z0-9_$]*", code_only(sql, nm).lower()))
                   != set(_re.findall(r"[a-z_][a-z0-9_$]*", code_only_(sql, nm).lower())) for nm in (False, True)):
        raise SystemExit("this tool reads: this SQL reads two ways (backslash escapes, $$ or q'' strings, "
                         "comments with # or /*!); write quotes in strings doubled ('it''s') instead")
    words = code_only_(sql).lower().split()
    first = words[0] if words else ""
    starts = ["select", "with", "values", "table", "show", "explain", "describe", "desc"]
    if duck:
        # DuckDB's own read-only statements: FROM-first selects, and these
        starts += ["from", "summarize", "pivot", "unpivot"]
    if first not in starts:
        raise SystemExit(f"this tool reads: one SELECT (or WITH, SHOW, EXPLAIN), not {first or 'nothing'!r}")
    if ";" in sql.strip().rstrip(";"):
        raise SystemExit("this tool reads: one statement at a time, with no ; inside it")
    if kind == "mysql" and _re.search(r"outfile|dumpfile", sql, _re.I):
        raise SystemExit("this tool reads: INTO OUTFILE and INTO DUMPFILE write files")
    if duck:
        # EXPLAIN ANALYZE runs the statement; the rest change files, settings or extensions
        if words[:2] == ["explain", "analyze"]:
            raise SystemExit("this tool reads: EXPLAIN ANALYZE runs the statement; EXPLAIN alone")
        bad = {"copy", "export", "import", "attach", "detach", "install", "load", "pragma", "set",
               "reset", "call", "checkpoint"}
        hit = sorted(bad & set(_re.findall(r"[a-z_]+", code_only_(sql).lower())))
        if hit:
            raise SystemExit(f"this tool reads: {', '.join(hit)} can write or change DuckDB itself")
    names = set(_re.findall(r"[a-z_][a-z0-9_$]*", code_only_(sql, names=True).lower()))
    doors = {
        "postgres": {"dblink", "dblink_exec", "dblink_connect", "dblink_connect_u", "dblink_send_query",
                     "lo_export", "lo_import", "lo_unlink", "lo_put", "lo_create", "lo_creat", "lo_from_bytea",
                     "pg_file_write", "pg_file_rename", "pg_file_unlink", "pg_file_sync", "pg_read_file",
                     "pg_read_binary_file", "pg_ls_dir", "pg_stat_file", "pg_ls_logdir", "pg_ls_waldir",
                     "pg_ls_tmpdir", "pg_terminate_backend", "pg_cancel_backend", "pg_reload_conf",
                     "pg_rotate_logfile", "set_config", "pg_notify", "pg_sleep", "pg_sleep_for", "pg_sleep_until",
                     "query_to_xml", "query_to_xml_and_xmlschema", "query_to_xmlschema", "cursor_to_xml"},
        "mysql": {"load_file", "sys_exec", "sys_eval", "sleep", "benchmark", "get_lock", "release_lock"},
        "oracle": {"httpuritype", "xdburitype", "dburitype"},
        "mssql": set(),
        # DuckDB's postgres, mysql and sqlite extensions: SQL sent as it is, past read_only
        "duck": {"postgres_query", "postgres_execute", "postgres_attach", "mysql_query", "mysql_execute",
                 "sqlite_attach"},
    }
    hit = sorted(names & (doors.get(kind, set()) | (doors["duck"] if duck else set())))
    if kind == "oracle":
        hit += sorted(n for n in names if n.startswith(("utl_", "dbms_", "ctxsys")))
    if hit:
        raise SystemExit(f"this tool reads: {', '.join(hit)} can write, reach outside the database, or run other SQL")
    if kind == "mssql":
        # T-SQL runs several statements without a ; between them, and has no read-only transaction
        bad = {"insert", "update", "delete", "merge", "into", "exec", "execute", "drop", "alter", "create",
               "truncate", "grant", "revoke", "deny", "backup", "restore", "dbcc", "bulk", "openrowset",
               "opendatasource", "openquery", "shutdown", "kill", "reconfigure", "commit", "rollback",
               "begin", "save", "waitfor", "use", "set", "declare", "go", "readtext", "writetext", "updatetext"}
        hit = sorted(bad & set(_re.findall(r"[a-z_]+", code_only_(sql).lower())))
        if hit or _re.search(r"\bxp_|\bsp_", code_only_(sql, names=True), _re.I):
            raise SystemExit(f"this tool reads: {', '.join(hit) or 'xp_/sp_ procedures'} can write or run other statements")
"#;

/// The SQL databases through DB-API: list, schema, query, then always a rollback.
const SQL: &str = r#"cur = con.cursor()
for s in PRE:
    cur.execute(s)
if A == "list":
    cur.execute(LIST)
elif A == "schema":
    sch, _, tab = X.rpartition(".")
    cur.execute(SCHEMA, (tab,))
else:
    one_read(X, KIND)
    if KIND == "mssql":
        cur.execute("select @@trancount"); before = cur.fetchone()[0]
    cur.execute(X)
show(cur)
if KIND == "mssql":
    while cur.nextset():
        pass
    cur.execute("select @@trancount")
    if cur.fetchone()[0] < before:
        con.rollback()
        raise SystemExit("the statement ended the transaction it ran in; everything left was rolled back")
con.rollback()
"#;

const POSTGRES: &str = r#"import psycopg
con = psycopg.connect(T, autocommit=False, connect_timeout=15)
con.read_only = True
PRE = []
LIST = "select table_schema, table_name, table_type from information_schema.tables where table_schema not in ('pg_catalog', 'information_schema') order by 1, 2"
SCHEMA = "select table_schema, column_name, data_type, is_nullable from information_schema.columns where table_name = %s order by table_schema, ordinal_position"
"#;

const MYSQL: &str = r#"import pymysql
con = pymysql.connect(host=U.hostname or "localhost", port=U.port or 3306, user=up.unquote(U.username or ""),
                      password=up.unquote(U.password or ""), database=U.path.lstrip("/") or None,
                      autocommit=False, connect_timeout=15)
PRE = ["start transaction read only"]
LIST = "select table_schema, table_name, table_type from information_schema.tables where table_schema = database() or database() is null order by 1, 2"
SCHEMA = "select column_name, data_type, is_nullable from information_schema.columns where table_schema = database() and table_name = %s order by ordinal_position"
"#;

const MSSQL: &str = r#"import pymssql
con = pymssql.connect(server=U.hostname or "localhost", port=str(U.port or 1433), user=up.unquote(U.username or ""),
                      password=up.unquote(U.password or ""), database=U.path.lstrip("/") or "master", autocommit=False, login_timeout=15)
# no read-only transaction here: two levels of transaction, so a COMMIT ends only the inner one
# (SQL Server commits nothing until the outermost), checked after and rolled back
PRE = ["begin transaction", "begin transaction"]
LIST = "select table_schema, table_name, table_type from information_schema.tables order by 1, 2"
SCHEMA = "select column_name, data_type, is_nullable from information_schema.columns where table_name = %s order by ordinal_position"
"#;

const ORACLE: &str = r#"import oracledb
con = oracledb.connect(user=up.unquote(U.username or ""), password=up.unquote(U.password or ""),
                       dsn=f"{U.hostname or 'localhost'}:{U.port or 1521}/{U.path.lstrip('/')}")
PRE = ["set transaction read only"]
LIST = "select owner, table_name, 'TABLE' from all_tables where owner not in ('SYS', 'SYSTEM', 'XDB', 'MDSYS', 'CTXSYS', 'OLAPSYS', 'WMSYS', 'ORDSYS', 'DVSYS', 'LBACSYS', 'AUDSYS', 'GSMADMIN_INTERNAL', 'OJVMSYS', 'DBSNMP', 'APPQOSSYS', 'ORDDATA') order by 1, 2"
SCHEMA = "select column_name, data_type, nullable from all_tab_columns where table_name = upper(:1) order by column_id"
"#;

const CLICKHOUSE: &str = r#"import clickhouse_connect
c = clickhouse_connect.get_client(host=U.hostname or "localhost", port=U.port or 8123, username=up.unquote(U.username or "default"),
                                  password=up.unquote(U.password or ""), database=U.path.lstrip("/") or "default",
                                  settings={"readonly": 1})
if A == "list":
    r = c.query("select database, name, engine from system.tables where database not in ('system', 'INFORMATION_SCHEMA', 'information_schema') order by 1, 2")
elif A == "schema":
    r = c.query("describe table " + X)
else:
    r = c.query(X)
table(r.column_names, r.result_rows[:LIMIT + 1])
"#;

const MONGO: &str = r#"import json, pymongo
from bson import json_util
cl = pymongo.MongoClient(T, serverSelectionTimeoutMS=15000)
name = U.path.lstrip("/")
db = cl[name] if name else None
def out(docs):
    docs = list(docs)
    for d in docs[:LIMIT]:
        print(json_util.dumps(d))
    if len(docs) > LIMIT:
        print(f"... more documents (first {LIMIT} shown)")
if A == "list":
    if db is None:
        table(["database"], [[n] for n in cl.list_database_names()])
    else:
        table(["collection", "documents"], [[n, db[n].estimated_document_count()] for n in sorted(db.list_collection_names())])
elif db is None:
    raise SystemExit("name the database in the URL: mongodb://host/DATABASE")
elif A == "schema":
    seen = {}
    for d in db[X].find({}, limit=200):
        for k, v in d.items():
            seen.setdefault(k, set()).add(type(v).__name__)
    table(["field", "types (in up to 200 documents)"], [[k, ", ".join(sorted(t))] for k, t in seen.items()])
else:
    # COLLECTION {filter}  or  COLLECTION [pipeline]
    coll, _, rest = X.strip().partition(" ")
    q = json_util.loads(rest) if rest.strip() else {}
    if isinstance(q, list):
        if any(isinstance(s, dict) and ({"$out", "$merge"} & set(s)) for s in q):
            raise SystemExit("this tool reads: a pipeline with $out or $merge writes, so it is refused")
        out(db[coll].aggregate(q + [{"$limit": LIMIT + 1}]))
    else:
        out(db[coll].find(q, limit=LIMIT + 1))
"#;

const REDIS: &str = r#"import redis, shlex
r = redis.Redis.from_url(T, socket_timeout=15, decode_responses=True)
READ = {"get", "mget", "strlen", "getrange", "exists", "type", "ttl", "pttl", "keys", "scan", "dbsize", "info",
        "hget", "hgetall", "hkeys", "hvals", "hlen", "hmget", "hexists", "hscan",
        "lrange", "llen", "lindex", "smembers", "scard", "sismember", "srandmember", "sscan",
        "zrange", "zrangebyscore", "zrevrange", "zcard", "zscore", "zrank", "zcount", "zscan",
        "xrange", "xrevrange", "xlen", "xinfo", "pfcount", "bitcount", "getbit", "object", "memory", "time",
        "json.get", "json.type", "ft._list", "ft.info", "ft.search", "ts.range", "ts.get", "ts.info"}
if A == "list":
    keys = []
    for k in r.scan_iter(count=500):
        keys.append(k)
        if len(keys) > LIMIT:
            break
    table(["key", "type"], [[k, r.type(k)] for k in keys])
elif A == "schema":
    t = r.type(X)
    size = {"string": r.strlen, "list": r.llen, "set": r.scard, "zset": r.zcard, "hash": r.hlen, "stream": r.xlen}.get(t)
    table(["key", "type", "ttl", "size"], [[X, t, r.ttl(X), size(X) if size else ""]])
else:
    argv = shlex.split(X)
    if not argv or argv[0].lower() not in READ:
        raise SystemExit(f"this tool reads: {argv[0] if argv else 'nothing'} is not one of the read commands ({', '.join(sorted(READ))})")
    v = r.execute_command(*argv)
    if isinstance(v, dict):
        table(["field", "value"], v.items())
    elif isinstance(v, (list, tuple)):
        table(["value"], [[x] for x in v])
    else:
        print(v)
"#;

const SQLITE: &str = r#"import sqlite3, pathlib
con = sqlite3.connect(pathlib.Path(T).resolve().as_uri() + "?mode=ro", uri=True)
# mode=ro alone still lets VACUUM INTO and ATTACH make new files: reads only
READS = {sqlite3.SQLITE_SELECT, sqlite3.SQLITE_READ, sqlite3.SQLITE_FUNCTION, sqlite3.SQLITE_RECURSIVE}
con.set_authorizer(lambda a, x, *r: sqlite3.SQLITE_OK if a in READS or (a == sqlite3.SQLITE_PRAGMA and x == "table_info") else sqlite3.SQLITE_DENY)
if A == "list":
    show(con.execute("select name, type from sqlite_master where type in ('table', 'view') order by name"))
elif A == "schema":
    show(con.execute("select name, type, \"notnull\", pk from pragma_table_info(?)", (X,)))
else:
    show(con.execute(X))
"#;

/// DuckDB: its own files, data files as the view `data`, and PostgreSQL or MySQL through its
/// extensions when their own driver is not there (fetched by the install step, under EXT).
const DUCK: &str = r#"import duckdb, os
con = duckdb.connect(config={"autoinstall_known_extensions": False, **({"extension_directory": EXT} if EXT else {})})
q = lambda s: "'" + s.replace("'", "''") + "'"
if KIND == "duckdb":
    con.execute(f"attach {q(T)} as src (read_only)"); con.execute("use src")
elif KIND in ("postgres", "mysql"):
    url = "mysql://" + T.split("://", 1)[1] if KIND == "mysql" else T
    con.execute(f"load {KIND}")
    con.execute(f"attach {q(url)} as src (type {KIND}, read_only)"); con.execute("use src")
else:
    con.execute(f"create view data as select * from {q(T)}")
# from here on no file but the data itself, no new database, no extension, and no way to undo that
import glob
mine = [T] if KIND == "duckdb" else sorted(glob.glob(T)) if KIND == "file" else []
con.execute("set allowed_paths = " + "[" + ", ".join(q(os.path.abspath(f)) for f in mine) + "]")
con.execute("set enable_external_access = false")
con.execute("set lock_configuration = true")
if A == "list":
    rel = con.sql("select table_schema, table_name, table_type from information_schema.tables order by 1, 2")
elif A == "schema":
    # a table name only: describe takes no quoted literal, so X must not carry SQL; a quoted
    # name ("my table", with "" for a quote) cannot end early
    if KIND != "file" and not _re.fullmatch(r'(?:[A-Za-z0-9_.]|"(?:[^"]|"")+")+', X):
        raise SystemExit('schema takes a table name: letters, digits, _ and ., or "quoted"')
    rel = con.sql(f"describe {X if KIND != 'file' else 'data'}")
else:
    # allowed_paths holds the data file itself, and DuckDB lets those be written: COPY ... TO it
    # would overwrite the user's file, so the same one-read rule as everywhere
    one_read(X, KIND, duck=True)
    rel = con.sql(X)
if rel is None:
    print("done")
else:
    table(rel.columns, rel.limit(LIMIT + 1).fetchall())
"#;

const ARCTIC: &str = r#"# pickled Python in a library (a symbol's data or its metadata) runs code when it is read
# (CWE-502): unpickling is turned off before ArcticDB loads, so such a symbol is refused instead
import pickle, _pickle
def _no_pickle(*a, **k):
    raise SystemExit("this symbol holds pickled Python objects, which run code when read: not read")
class _NoUnpickler:
    def __init__(self, *a, **k):
        _no_pickle()
pickle.loads = pickle.load = _pickle.loads = _pickle.load = _no_pickle
pickle.Unpickler = _pickle.Unpickler = _NoUnpickler
import arcticdb as adb
ac = adb.Arctic(T)
if A == "list":
    for n in ac.list_libraries():
        print(n)
elif A == "symbols":
    for s in sorted(ac[X].list_symbols()):
        print(s)
elif A in ("read", "schema"):
    libname, _, sym = X.partition("/")
    if not sym:
        raise SystemExit("read and schema take LIBRARY/SYMBOL")
    lib = ac[libname]
    d = lib.get_description(sym)
    if A == "schema":
        print("rows", d.row_count, "\nindex", d.index, "\ncolumns")
        for c in d.columns:
            print(" ", c.name, c.dtype)
    else:
        print(lib.head(sym, n=LIMIT).data.to_string())
        print(f"[{d.row_count} rows in all; first {LIMIT} shown]")
else:
    raise SystemExit("ArcticDB: list, symbols LIBRARY, schema LIBRARY/SYMBOL, read LIBRARY/SYMBOL")
"#;

fn install(lab: &mut Lab, req: &str, module: &str) -> Result<(), String> {
    if crate::poly::has_py(lab, module) {
        return Ok(());
    }
    let o = crate::poly::install(lab, &[format!("pypi:{req}")]);
    if o.ok() && crate::poly::has_py(lab, module) {
        Ok(())
    } else {
        Err(format!("could not install {req}: {}", o.text()))
    }
}

/// Put the target's driver into the lab (the install step has the network). PostgreSQL and
/// MySQL fall back to DuckDB and its extension when their driver will not install.
pub fn prepare(lab: &mut Lab, k: Kind) -> Result<Via, String> {
    let Some((req, module)) = needs(k) else {
        return Ok(Via::Driver);
    };
    match install(lab, req, module) {
        Ok(()) => Ok(Via::Driver),
        Err(e) if matches!(k, Kind::Postgres | Kind::Mysql) => {
            install(lab, "duckdb", "duckdb")
                .map_err(|e2| format!("{e}\nand the DuckDB fallback: {e2}"))?;
            let ext = if k == Kind::Postgres {
                "postgres"
            } else {
                "mysql"
            };
            let dir = lab.dir.join("duckdb-ext");
            let code = format!(
                "import duckdb; duckdb.connect(config={{'extension_directory': {}}}).install_extension({})",
                json!(dir.to_string_lossy()),
                json!(ext)
            );
            // the lab's python is the model's to replace: run it sandboxed like its code (CWE-653)
            let o = crate::lab::exec(
                std::process::Command::new(crate::poly::py_exe(lab)).args(["-I", "-c", &code]),
                std::time::Duration::from_secs(600),
            )
            .map_err(|e| e.to_string())?;
            if !o.ok() {
                return Err(format!(
                    "{e}\nand DuckDB's {ext} extension did not install: {}",
                    o.stderr
                ));
            }
            Ok(Via::Duckdb(
                e.lines().last().unwrap_or("").trim().to_string(),
            ))
        }
        Err(e) => Err(e),
    }
}

/// Run one action: prepare the lab, then the query in the sandbox.
pub fn ask(lab: &mut Lab, target: &str, action: &str, arg: &str) -> (String, bool) {
    let k = match kind(target) {
        Ok(k) => k,
        Err(e) => return (e, true),
    };
    let via = match prepare(lab, k) {
        Ok(v) => v,
        Err(e) => return (e, true),
    };
    let ext = lab.dir.join("duckdb-ext");
    let ext = if matches!(via, Via::Duckdb(_)) {
        ext.to_string_lossy().into_owned()
    } else {
        String::new()
    };
    let c = match code(target, action, arg, &via, &ext) {
        Ok(c) => c,
        Err(e) => return (e, true),
    };
    let o = crate::poly::run(lab, "python", &c);
    let mut t = o.text();
    if let Via::Duckdb(why) = &via {
        t.push_str(&format!("\n[pacwiz: read through DuckDB, because the database's own driver would not install here: {why}]"));
    }
    (t, !o.ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_are_told_apart() {
        for (t, k) in [
            ("a.sqlite", Kind::Sqlite),
            ("x/y.DB", Kind::Sqlite),
            ("w.duckdb", Kind::Duckdb),
            ("postgresql://u@h/db", Kind::Postgres),
            ("mysql://h/db", Kind::Mysql),
            ("mariadb://h/db", Kind::Mysql),
            ("mssql://sa@h/db", Kind::Mssql),
            ("oracle://u@h/svc", Kind::Oracle),
            ("clickhouse://h", Kind::Clickhouse),
            ("mongodb+srv://c.example/db", Kind::Mongo),
            ("rediss://h:6380/0", Kind::Redis),
            ("data/*.parquet", Kind::File),
            ("lmdb:///tmp/arctic", Kind::Arctic),
            ("s3://bucket?region=x", Kind::Arctic),
        ] {
            assert_eq!(kind(t).unwrap(), k, "{t}");
        }
        assert!(kind("notes.txt").is_err());
        assert!(code("a.db", "drop", "", &Via::Driver, "").is_err());
    }

    #[test]
    fn each_database_has_its_own_driver_and_duckdb_only_stands_in() {
        for (t, m) in [
            ("postgres://h/d", "import psycopg"),
            ("mariadb://h/d", "import pymysql"),
            ("mssql://h/d", "import pymssql"),
            ("oracle://h/d", "import oracledb"),
            ("clickhouse://h", "import clickhouse_connect"),
            ("mongodb://h/d", "import json, pymongo"),
            ("redis://h", "import redis"),
        ] {
            let c = code(t, "list", "", &Via::Driver, "").unwrap();
            assert!(c.contains(m) && !c.contains("import duckdb"), "{t}");
        }
        assert!(code(
            "postgres://h/d",
            "list",
            "",
            &Via::Duckdb(String::new()),
            ""
        )
        .unwrap()
        .contains("import duckdb"));
        // the extension folder is in the code, not in the (shared) environment
        let c = code(
            "postgres://h/d",
            "list",
            "",
            &Via::Duckdb(String::new()),
            "/l/x",
        )
        .unwrap();
        assert!(
            c.starts_with("T, A, X, KIND, EXT = ") && c.contains(", \"/l/x\"\n"),
            "{c}"
        );
        assert!(!c.contains("PACWIZ_DUCKDB_EXT"));
        // DuckDB queries pass the one-read rule, and schema takes a name only
        let q = code(
            "w.duckdb",
            "query",
            "copy t to 'w.duckdb'",
            &Via::Driver,
            "",
        )
        .unwrap();
        assert!(
            q.contains("    one_read(X, KIND, duck=True)\n    rel = con.sql(X)"),
            "{q}"
        );
        assert!(q.contains(r#"_re.fullmatch(r'(?:[A-Za-z0-9_.]|"(?:[^"]|"")+")+', X)"#));
        assert_eq!(needs(Kind::Sqlite), None);
    }

    #[test]
    fn arguments_reach_python_as_literals_not_code() {
        let c = code(
            "a.db",
            "schema",
            "x\"); import os; os.system(\"id",
            &Via::Driver,
            "",
        )
        .unwrap();
        assert!(
            c.starts_with("T, A, X, KIND, EXT = \"a.db\", \"schema\", \"x\\\"); import os; os.system(\\\"id\", \"sqlite\", \"\"\n"),
            "{c}"
        );
    }

    #[test]
    fn only_one_read_gets_through() {
        if !crate::prov::on_path("python3") {
            return;
        }
        let check = r#"
def refused(q, k):
    try:
        one_read(q, k)
    except SystemExit:
        return True
    return False
for k in ("postgres", "mysql", "mssql", "oracle"):
    for q in ["select 1", "  /* c */ SELECT * FROM t;", "with a as (select 1) select * from a", "select 'a' || 'b'"]:
        assert not refused(q, k), (k, q)
    for q in ["insert into t values (1)", "commit; insert into t values (1)", "select 1; delete from t",
              "begin commit; insert into t values(1); end;", "declare x int", "select 1 -- ; drop", "select ';'", "", "   ", "/* only */"]:
        assert refused(q, k), (k, q)
assert refused("select * from t into outfile '/tmp/x'", "mysql")
assert refused("copy (select 1) to 'data.csv'", "duckdb") and refused("COPY t TO 'x.parquet'", "file")
assert refused("select 1 insert into t values (1)", "mssql")
assert refused("select 1 commit", "mssql")
assert refused("select * into newt from t", "mssql")
assert refused("select 1 exec xp_cmdshell 'x'", "mssql")
assert refused("select dblink_exec('db', 'delete from t')", "postgres")
assert refused("select lo_export(1, '/tmp/x')", "postgres")
assert refused("select * from query_to_xml('select 1', true, true, '')", "postgres")
assert refused("SELECT pg_read_file('/etc/passwd')", "postgres")
assert not refused("select count(*) from pg_tables", "postgres")
assert refused("select load_file('/etc/passwd')", "mysql")
assert refused("select sleep(100)", "mysql")
assert refused("select utl_http.request('http://x') from dual", "oracle")
assert refused("select httpuritype('http://x').getclob() from dual", "oracle")
assert refused("SELECT DBMS_PIPE.receive_message('a', 1) from dual", "oracle")
assert not refused("select owner, table_name from all_tables", "oracle")
assert not refused("select 'please update' as note from [insert]", "mssql"), "words inside quotes are text"
assert refused("select 'a'' x' insert into t values (1)", "mssql"), "doubled quotes stay inside"
assert code_only("a 'b;c' [d]]e] \"f\" -- g\nh /* i */ j") .split() == ["a", "x", "x", "x", "h", "j"]
# quoted identifiers still name the function they call
assert refused('select "dblink_exec"(\'db\', \'delete from t\')', "postgres")
assert refused('select pg_catalog."lo_export"(1, \'/tmp/x\')', "postgres")
assert refused("select `sys_exec`('id')", "mysql")
assert refused('select "UTL_HTTP".request(\'http://x\') from dual', "oracle")
assert not refused("select 'dblink_exec' as s", "postgres"), "a string is text"
# backslash escapes, other quoting and comments hide nothing
assert refused("select E'\\'', dblink_exec('h','drop table t'), ''", "postgres")
assert refused("select '\\'', load_file('/etc/passwd'), ''", "mysql")
assert refused('select U&"d\\0062link_exec"(\'h\',\'x\')', "postgres")
assert refused("select $$'$$, dblink_exec('h','x'), $$'$$", "postgres")
assert refused("select a[']'], dblink_exec('h','x'), ''", "postgres")
assert refused("select 1 --x, load_file('/etc/passwd')", "mysql")
assert refused("select 1 /*! , load_file('/etc/passwd') */", "mysql")
assert refused("select 1 #'\n, load_file('/x'), '", "mysql")
assert refused("select q'[']', utl_http.request('x'), '' from dual", "oracle")
for q, k in [("select E'a\\tb' as s", "postgres"), ("select 'it''s'", "mysql"), ("select q'[a]' from dual", "oracle"), ("select 1 -- note", "mysql"), ("select price$ from t", "postgres")]:
    assert not refused(q, k), (k, q)
# DuckDB: its extensions' raw SQL, statements that write or reconfigure, and its own reads
for k in ("duckdb", "file", "postgres", "mysql"):
    def r(q): 
        try:
            one_read(q, k, duck=True)
        except SystemExit:
            return True
        return False
    assert r("select * from postgres_query('src', 'delete from t')")
    assert r("select * from \"postgres_execute\"('src', 'drop table t')")
    assert r("select * from mysql_query('src', 'x')") and r("select mysql_execute('src', 'x')")
    assert r("explain analyze select 1") and not r("explain select 1")
    for q in ["copy t to 'x'", "select 1 from t, (pragma x)", "select * from t where load", "call x()",
              "select 1; attach 'x'", "set x = 1", "install httpfs"]:
        assert r(q), (k, q)
    for q in ["from t", "summarize t", "pivot t on a using sum(b)", "unpivot t on a, b into name k value v",
              "describe t", "show tables", "select \"load\" from t"]:
        assert not r(q), (k, q)
assert refused("from t", "postgres"), "FROM-first is DuckDB's own"
print("ok")
"#;
        let code = format!("T = 'x'\n{SHOW}{check}");
        let o = std::process::Command::new("python3")
            .args(["-I", "-c", &code])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "ok");
    }

    /// The fuzz target (fuzz/fuzz_targets/parsers.rs) checks this first line: keep them in step.
    #[test]
    fn the_arguments_open_the_code_as_one_line_of_literals() {
        let c = code("t.sqlite", "query", "x\"; import os", &Via::Driver, "").unwrap();
        let first = c.lines().next().unwrap();
        assert!(
            first.starts_with("T, A, X, KIND, EXT = \"t.sqlite\", \"query\", \""),
            "{first}"
        );
    }
}
