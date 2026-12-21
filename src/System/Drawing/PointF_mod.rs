use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+PointF")]
cordl_type! {
    #[il2cpp("System.Drawing", "PointF", feature = "System+Drawing+PointF")]
    struct PointF {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::PointF>,
        }
        fields {
            pub x: f32,
            pub y: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PointF1(other: crate::System::Drawing::PointF) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_X() -> f32;
            inst fn get_Y() -> f32;
            static fn op_Equality(left: crate::System::Drawing::PointF, right: crate::System::Drawing::PointF) -> bool;
        }
    }
}
