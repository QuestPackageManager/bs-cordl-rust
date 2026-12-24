use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsProcessable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsProcessable", feature = "Org+BouncyCastle+Cms+CmsProcessable")]
    interface CmsProcessable, contract = CmsProcessable_Methods {
        methods {
            virtual(1) fn GetContent() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Write(outStream: __il::Gc<crate::System::IO::Stream>);
        }
    }
}
