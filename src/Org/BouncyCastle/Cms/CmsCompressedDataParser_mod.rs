use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsCompressedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsCompressedDataParser", feature = "Org+BouncyCastle+Cms+CmsCompressedDataParser")]
    class CmsCompressedDataParser: crate::Org::BouncyCastle::Cms::CmsContentInfoParser {
        methods {
            inst fn GetContent() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            ctor fn New_Il2CppArray0(compressedData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(compressedData: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppArray0(compressedData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(compressedData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
