use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+AlertDescription")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "AlertDescription")]
    enum AlertDescription: u8 {
        CloseNotify = 0u8,
        UnexpectedMessage = 10u8,
        BadRecordMAC = 20u8,
        DecryptionFailed_RESERVED = 21u8,
        RecordOverflow = 22u8,
        DecompressionFailure = 30u8,
        HandshakeFailure = 40u8,
        NoCertificate_RESERVED = 41u8,
        BadCertificate = 42u8,
        UnsupportedCertificate = 43u8,
        CertificateRevoked = 44u8,
        CertificateExpired = 45u8,
        CertificateUnknown = 46u8,
        IlegalParameter = 47u8,
        UnknownCA = 48u8,
        AccessDenied = 49u8,
        DecodeError = 50u8,
        DecryptError = 51u8,
        ExportRestriction = 60u8,
        ProtocolVersion = 70u8,
        InsuficientSecurity = 71u8,
        InternalError = 80u8,
        UserCancelled = 90u8,
        NoRenegotiation = 100u8,
        UnsupportedExtension = 110u8,
    }
}
