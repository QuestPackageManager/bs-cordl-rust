use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+MiscFacetsChecker")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "MiscFacetsChecker", feature = "System+Xml+Schema+MiscFacetsChecker")]
    class MiscFacetsChecker: crate::System::Xml::Schema::FacetsChecker {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
