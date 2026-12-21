use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+PlusNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "PlusNode", feature = "System+Xml+Schema+PlusNode")]
    class PlusNode: crate::System::Xml::Schema::InteriorNode {
        methods {
            virtual(5) fn ConstructPos(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_IsNullable() -> bool;
        }
    }
}
