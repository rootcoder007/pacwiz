# T2 SDE package

`package/develop/pacwiz` is the package for T2 SDE (t2sde.org; the source tree
at svn.exactcode.de `t2/trunk`, mirrored to github.com/rxrbln/t2sde), in the
layout of the T2 tree: copy `package/develop/pacwiz` into a T2 checkout as it
is.

T2 builds it with cargo (`cargo install --locked`, from `core/`, the
program's crate). The `[D]` checksum is T2's: the SHA-224 of the decompressed
tarball (`gzip -dc pacwiz-X.Y.Z.tar.gz | sha224sum`). It is `0` until the
first release; at a release it becomes the line T2's
`scripts/Download -mk-cksum` prints for the tag's tarball.

To try it in a T2 tree (on T2, as root):

    cp -R packaging/community/t2/package/develop/pacwiz /usr/src/t2-src/package/develop/
    cd /usr/src/t2-src
    scripts/Check-PkgFormat pacwiz
    t2 install -optional-deps=no pacwiz

The `t2` job in `.github/workflows/pkgs.yml` runs `ci.sh` in the root file
system of a T2 ISO (T2 publishes no container image), on x86-64 and arm64:
it checks the `.desc`, gives this commit's source archive the checksum T2
computes, builds and installs the package with `Build-Pkg`, and runs the
installed program. Rust there comes from rustup: T2 builds its own rustc
with LLVM, which takes hours.

Status: not yet submitted to T2 (that waits for the first release).
