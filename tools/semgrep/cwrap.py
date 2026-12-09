import ctypes

liboqs = ctypes.CDLL("liboqs.so")


def verify_bad(pk, msg, sig):
    # ruleid: cwrap-length-unchecked-python
    return liboqs.OQS_SIG_verify(None, msg, len(msg), sig, 3309, pk)


def verify_ok(pk, msg, sig):
    if len(sig) != 3309 or len(pk) != 1952:
        raise ValueError("wrong length")
    # ok: cwrap-length-unchecked-python
    return liboqs.OQS_SIG_verify(None, msg, len(msg), sig, 3309, pk)


def decaps_ok(sk, ct):
    assert len(ct) == 1088
    # ok: cwrap-length-unchecked-python
    return liboqs.OQS_KEM_decaps(None, None, ct, sk)


def not_c(obj, x):
    # ok: cwrap-length-unchecked-python
    return obj.sign(x)
