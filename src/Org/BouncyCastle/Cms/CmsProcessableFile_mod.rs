use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsProcessableFile")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsProcessableFile", feature = "Org+BouncyCastle+Cms+CmsProcessableFile")]
    class CmsProcessableFile: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsProcessable,
            crate::Org::BouncyCastle::Cms::CmsReadable,
        }
        fields {
            pub _file: __il::Gc<crate::System::IO::FileInfo>,
            pub _bufSize: i32,
        }
        consts {
            DefaultBufSize: i32 = 32768i32;
        }
        methods {
            virtual(9) fn GetContent() -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_FileInfo0(file: __il::Gc<crate::System::IO::FileInfo>);
            ctor fn New_i32_1(file: __il::Gc<crate::System::IO::FileInfo>, bufSize: i32);
            virtual(8) fn Write(zOut: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_FileInfo0(file: __il::Gc<crate::System::IO::FileInfo>) = ".ctor";
            inst fn _ctor_i32_1(file: __il::Gc<crate::System::IO::FileInfo>, bufSize: i32) = ".ctor";
        }
    }
}
