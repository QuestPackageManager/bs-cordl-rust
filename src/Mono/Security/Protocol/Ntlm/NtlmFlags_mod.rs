use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Protocol+Ntlm+NtlmFlags")]
cordl_type! {
    #[il2cpp("Mono.Security.Protocol.Ntlm", "NtlmFlags")]
    enum NtlmFlags: i32 {
        Negotiate128 = 536870912i32,
        Negotiate56 = -2147483648i32,
        NegotiateAlwaysSign = 32768i32,
        NegotiateDomainSupplied = 4096i32,
        NegotiateNtlm = 512i32,
        NegotiateNtlm2Key = 524288i32,
        NegotiateOem = 2i32,
        NegotiateUnicode = 1i32,
        NegotiateWorkstationSupplied = 8192i32,
        RequestTarget = 4i32,
    }
}
