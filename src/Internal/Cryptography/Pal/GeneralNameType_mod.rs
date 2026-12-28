use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Cryptography+Pal+GeneralNameType")]
cordl_type! {
    #[il2cpp("Internal.Cryptography.Pal", "GeneralNameType")]
    enum GeneralNameType: i32 {
        OtherName = 0i32,
        Email = 1i32,
        DnsName = 2i32,
        X400Address = 3i32,
        DirectoryName = 4i32,
        EdiPartyName = 5i32,
        UniformResourceIdentifier = 6i32,
        IPAddress = 7i32,
        RegisteredId = 8i32,
        ;
        Rfc822Name = Email,
    }
}
