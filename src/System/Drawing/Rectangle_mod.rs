use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+Rectangle")]
cordl_type! {
    #[il2cpp("System.Drawing", "Rectangle", feature = "System+Drawing+Rectangle")]
    struct Rectangle {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::Rectangle>,
        }
        fields {
            pub x: i32,
            pub y: i32,
            pub width: i32,
            pub height: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Rectangle1(other: crate::System::Drawing::Rectangle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Height() -> i32;
            inst fn get_Width() -> i32;
            inst fn get_X() -> i32;
            inst fn get_Y() -> i32;
            static fn op_Equality(left: crate::System::Drawing::Rectangle, right: crate::System::Drawing::Rectangle) -> bool;
        }
    }
}
