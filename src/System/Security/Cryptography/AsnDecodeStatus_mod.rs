use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AsnDecodeStatus")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AsnDecodeStatus")]
    enum AsnDecodeStatus: i32 {
        _cordl_Ok = 0i32 => "Ok",
        BadAsn = 1i32,
        BadTag = 2i32,
        BadLength = 3i32,
        InformationNotAvailable = 4i32,
        NotDecoded = -1i32,
    }
}
