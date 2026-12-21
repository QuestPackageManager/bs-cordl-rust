use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+BitVector32")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "BitVector32", feature = "System+Collections+Specialized+BitVector32")]
    struct BitVector32 {
        fields {
            pub _data: u32,
        }
        methods {
            static fn CreateMask_0() -> i32 = "CreateMask";
            static fn CreateMask_i32_1(previous: i32) -> i32 = "CreateMask";
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_1() -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_BitVector32_0(value: crate::System::Collections::Specialized::BitVector32) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn get_Item(bit: i32) -> bool;
            inst fn set_Item(bit: i32, value: bool);
        }
    }
}
