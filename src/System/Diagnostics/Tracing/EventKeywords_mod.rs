use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Tracing+EventKeywords")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Tracing", "EventKeywords")]
    enum EventKeywords: i64 {
        None = 0i64,
        MicrosoftTelemetry = 562949953421312i64,
        WdiDiagnostic = 1125899906842624i64,
        Sqm = 2251799813685248i64,
        AuditFailure = 4503599627370496i64,
        AuditSuccess = 9007199254740992i64,
        EventLogClassic = 36028797018963968i64,
        All = -1i64,
        ;
        WdiContext = MicrosoftTelemetry,
        CorrelationHint = AuditFailure,
    }
}
