use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+Color")]
cordl_type! {
    #[il2cpp("System.Drawing", "Color", feature = "System+Drawing+Color")]
    struct Color {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::Color>,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub value: i64,
            pub knownColor: i16,
            pub state: i16,
        }
        methods {
            inst fn Equals_Color1(other: crate::System::Drawing::Color) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_A() -> u8;
            inst fn get_B() -> u8;
            inst fn get_G() -> u8;
            inst fn get_IsKnownColor() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_R() -> u8;
            inst fn get_Value() -> i64;
            static fn op_Equality(left: crate::System::Drawing::Color, right: crate::System::Drawing::Color) -> bool;
        }
    }
}
