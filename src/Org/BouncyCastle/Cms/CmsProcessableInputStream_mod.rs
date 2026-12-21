use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsProcessableInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsProcessableInputStream", feature = "Org+BouncyCastle+Cms+CmsProcessableInputStream")]
    class CmsProcessableInputStream: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsProcessable,
            crate::Org::BouncyCastle::Cms::CmsReadable,
        }
        fields {
            pub input: __il::Gc<crate::System::IO::Stream>,
            pub used: bool,
        }
        methods {
            virtual(10) fn CheckSingleUsage();
            virtual(9) fn GetContent() -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(input: __il::Gc<crate::System::IO::Stream>);
            virtual(8) fn Write(output: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
