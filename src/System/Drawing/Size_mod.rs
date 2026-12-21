use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+Size")]
cordl_type! {
    #[il2cpp("System.Drawing", "Size", feature = "System+Drawing+Size")]
    struct Size {
        implements {
            crate::System::IEquatable_1<crate::System::Drawing::Size>,
        }
        fields {
            pub width: i32,
            pub height: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Size1(other: crate::System::Drawing::Size) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Height() -> i32;
            inst fn get_Width() -> i32;
            static fn op_Equality(sz1: crate::System::Drawing::Size, sz2: crate::System::Drawing::Size) -> bool;
        }
    }
}
