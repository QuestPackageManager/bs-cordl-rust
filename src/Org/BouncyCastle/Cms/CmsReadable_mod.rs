use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsReadable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsReadable", feature = "Org+BouncyCastle+Cms+CmsReadable")]
    interface CmsReadable, contract = CmsReadable_Methods {
        methods {
            virtual(0) fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
