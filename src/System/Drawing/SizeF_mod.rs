use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+SizeF")]
cordl_type! {
    #[il2cpp("System.Drawing", "SizeF", feature = "System+Drawing+SizeF")]
    struct SizeF {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::SizeF>,
        }
        fields {
            pub width: f32,
            pub height: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SizeF1(other: crate::System::Drawing::SizeF) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Height() -> f32;
            inst fn get_Width() -> f32;
            static fn op_Equality(sz1: crate::System::Drawing::SizeF, sz2: crate::System::Drawing::SizeF) -> bool;
        }
    }
}
