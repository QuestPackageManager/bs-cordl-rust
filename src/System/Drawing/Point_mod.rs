use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+Point")]
cordl_type! {
    #[il2cpp("System.Drawing", "Point", feature = "System+Drawing+Point")]
    struct Point {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::Point>,
        }
        fields {
            pub x: i32,
            pub y: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Point1(other: crate::System::Drawing::Point) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_X() -> i32;
            inst fn get_Y() -> i32;
            static fn op_Equality(left: crate::System::Drawing::Point, right: crate::System::Drawing::Point) -> bool;
        }
    }
}
