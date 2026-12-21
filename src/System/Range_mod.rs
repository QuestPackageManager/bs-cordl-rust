use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Range")]
cordl_type! {
    #[il2cpp("System", "Range", feature = "System+Range")]
    struct Range {
        implements {
            crate::System::IEquatable_1<crate::System::Range>,
        }
        fields {
            pub _Start_k__BackingField: crate::System::Index,
            pub _End_k__BackingField: crate::System::Index,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Range1(other: crate::System::Range) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(start: crate::System::Index, end: crate::System::Index) = ".ctor";
            inst fn get_End() -> crate::System::Index;
            inst fn get_Start() -> crate::System::Index;
        }
    }
}
