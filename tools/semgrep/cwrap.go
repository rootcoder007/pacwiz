package oqs

// #include <oqs/oqs.h>
import "C"

import (
	"errors"
	"unsafe"
)

func VerifyBad(pk, msg, sig []byte) bool {
	// ruleid: cwrap-length-unchecked-go
	return C.OQS_SIG_verify(nil, (*C.uint8_t)(unsafe.Pointer(&msg[0])), C.size_t(3309), (*C.uint8_t)(unsafe.Pointer(&sig[0])), 3309, (*C.uint8_t)(unsafe.Pointer(&pk[0]))) == 0
}

func VerifyOK(pk, msg, sig []byte) (bool, error) {
	if len(sig) != 3309 || len(pk) != 1952 {
		return false, errors.New("wrong length")
	}
	// ok: cwrap-length-unchecked-go
	return C.OQS_SIG_verify(nil, (*C.uint8_t)(unsafe.Pointer(&msg[0])), C.size_t(len(msg)), (*C.uint8_t)(unsafe.Pointer(&sig[0])), 3309, (*C.uint8_t)(unsafe.Pointer(&pk[0]))) == 0, nil
}

func Mean(x []float64) float64 {
	// ok: cwrap-length-unchecked-go
	return float64(C.fast_mean(nil))
}
