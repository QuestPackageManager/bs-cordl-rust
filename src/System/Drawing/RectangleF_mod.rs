use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+RectangleF")]
cordl_type! {
    #[il2cpp("System.Drawing", "RectangleF", feature = "System+Drawing+RectangleF")]
    struct RectangleF {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::RectangleF>,
        }
        fields {
            pub x: f32,
            pub y: f32,
            pub width: f32,
            pub height: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RectangleF1(other: crate::System::Drawing::RectangleF) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Height() -> f32;
            inst fn get_Width() -> f32;
            inst fn get_X() -> f32;
            inst fn get_Y() -> f32;
            static fn op_Equality(left: crate::System::Drawing::RectangleF, right: crate::System::Drawing::RectangleF) -> bool;
        }
    }
}
