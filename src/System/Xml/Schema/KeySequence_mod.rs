use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+KeySequence")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "KeySequence", feature = "System+Xml+Schema+KeySequence")]
    class KeySequence: __il::Il2CppObject {
        fields {
            pub ks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::TypedObject>>>,
            pub dim: i32,
            pub hashcode: i32,
            pub posline: i32,
            pub poscol: i32,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsQualified() -> bool;
            ctor fn New(dim: i32, line: i32, col: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(dim: i32, line: i32, col: i32) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_PosCol() -> i32;
            inst fn get_PosLine() -> i32;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
