use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsContentInfoParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsContentInfoParser", feature = "Org+BouncyCastle+Cms+CmsContentInfoParser")]
    class CmsContentInfoParser: __il::Il2CppObject {
        fields {
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfoParser>,
            pub data: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            inst fn Close();
            ctor fn New(data: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(data: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
