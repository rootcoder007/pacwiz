// pacwiz's Java agent (JAVA_TOOL_OPTIONS=-javaagent:...): lets Java code in the sandbox use pacwiz's
// proxy. Java sends a proxy password over HTTPS only from an Authenticator the program installs,
// so this installs one, answering only the pacwiz proxy's own host and port. And Java ignores
// SSL_CERT_FILE, so the proxy's certificate (for sites that get a key) is added to what it trusts.
import java.io.FileInputStream;
import java.net.Authenticator;
import java.net.PasswordAuthentication;
import java.net.URI;
import java.security.KeyStore;
import java.security.cert.CertificateFactory;
import java.security.cert.X509Certificate;
import javax.net.ssl.SSLContext;
import javax.net.ssl.TrustManager;
import javax.net.ssl.TrustManagerFactory;
import javax.net.ssl.X509TrustManager;

public final class PacwizAgent {
    public static void premain(String args) {
        try {
            String p = System.getenv("HTTPS_PROXY");
            if (p != null && !p.isEmpty()) {
                URI u = URI.create(p);
                String info = u.getUserInfo();
                if (info != null && info.indexOf(':') > 0) {
                    String user = info.substring(0, info.indexOf(':'));
                    char[] pass = info.substring(info.indexOf(':') + 1).toCharArray();
                    String host = u.getHost();
                    int port = u.getPort();
                    // Basic over an HTTPS tunnel is off by default since Java 8u111
                    System.setProperty("jdk.http.auth.tunneling.disabledSchemes", "");
                    System.setProperty("jdk.http.auth.proxying.disabledSchemes", "");
                    Authenticator.setDefault(new Authenticator() {
                        @Override
                        protected PasswordAuthentication getPasswordAuthentication() {
                            boolean ours = getRequestorType() == RequestorType.PROXY
                                    && getRequestingPort() == port
                                    && host.equals(getRequestingHost());
                            return ours ? new PasswordAuthentication(user, pass.clone()) : null;
                        }
                    });
                }
            }
            String ca = System.getenv("PACWIZ_PROXY_CA");
            if (ca != null && !ca.isEmpty()) {
                trust(ca);
            }
        } catch (Exception e) {
            System.err.println("pacwiz agent: " + e);
        }
    }

    // the default trust, and the proxy's certificate beside it
    private static void trust(String pem) throws Exception {
        TrustManagerFactory def = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm());
        def.init((KeyStore) null);
        KeyStore ks = KeyStore.getInstance(KeyStore.getDefaultType());
        ks.load(null, null);
        // the file is a bundle (the systems authorities, then the proxys): every one of them
        try (FileInputStream in = new FileInputStream(pem)) {
            int i = 0;
            for (java.security.cert.Certificate c : CertificateFactory.getInstance("X.509").generateCertificates(in)) {
                ks.setCertificateEntry("pacwiz-" + i++, c);
            }
        }
        TrustManagerFactory own = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm());
        own.init(ks);
        X509TrustManager a = first(def), b = first(own);
        X509TrustManager both = new X509TrustManager() {
            @Override
            public void checkClientTrusted(X509Certificate[] c, String t) throws java.security.cert.CertificateException {
                a.checkClientTrusted(c, t);
            }
            @Override
            public void checkServerTrusted(X509Certificate[] c, String t) throws java.security.cert.CertificateException {
                try {
                    a.checkServerTrusted(c, t);
                } catch (java.security.cert.CertificateException e) {
                    b.checkServerTrusted(c, t);
                }
            }
            @Override
            public X509Certificate[] getAcceptedIssuers() {
                X509Certificate[] x = a.getAcceptedIssuers(), y = b.getAcceptedIssuers();
                X509Certificate[] all = java.util.Arrays.copyOf(x, x.length + y.length);
                System.arraycopy(y, 0, all, x.length, y.length);
                return all;
            }
        };
        // nosemgrep: java.lang.security.audit.weak-ssl-context.weak-ssl-context -- "TLS" negotiates only TLS 1.3 and 1.2: the JDK disables everything older (jdk.tls.disabledAlgorithms)
        SSLContext ctx = SSLContext.getInstance("TLS");
        ctx.init(null, new TrustManager[] {both}, null);
        SSLContext.setDefault(ctx);
    }

    private static X509TrustManager first(TrustManagerFactory f) {
        for (TrustManager t : f.getTrustManagers()) {
            if (t instanceof X509TrustManager) {
                return (X509TrustManager) t;
            }
        }
        throw new IllegalStateException("no X509 trust manager");
    }
}
