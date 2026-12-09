sig_verify_bad <- function(pk, msg, sig) {
  # ruleid: cwrap-length-unchecked-r
  .Call("C_oqs_sig_verify", pk, msg, sig)
}

sig_verify_ok <- function(pk, msg, sig) {
  if (length(pk) != 1952L || length(sig) != 3309L) stop("wrong length")
  # ok: cwrap-length-unchecked-r
  .Call("C_oqs_sig_verify", pk, msg, sig)
}

kem_decaps_ok <- function(sk, ct) {
  stopifnot(length(sk) == 2400L, length(ct) == 1088L)
  # ok: cwrap-length-unchecked-r
  .Call(C_kem_decaps, sk, ct)
}

mean_not_crypto <- function(x) {
  # ok: cwrap-length-unchecked-r
  .Call("C_fast_mean", x)
}
