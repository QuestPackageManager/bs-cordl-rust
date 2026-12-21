use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_TextProcessingStack_1")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextProcessingStack`1", feature = "TMPro+TMP_TextProcessingStack_1")]
    struct TMP_TextProcessingStack_1<T> {
        fields {
            pub itemStack: __il::Gc<__il::Il2CppArray<T>>,
            pub index: i32,
            pub m_DefaultItem: T,
            pub m_Capacity: i32,
            pub m_RolloverSize: i32,
            pub m_Count: i32,
        }
        consts {
            k_DefaultCapacity: i32 = 4i32;
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            inst fn CurrentItem() -> T;
            inst fn Peek() -> T;
            inst fn Pop() -> T;
            inst fn PreviousItem() -> T;
            inst fn Push(item: T);
            inst fn Remove() -> T;
            static fn SetDefault_Il2CppArray_T0(stack: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_TextProcessingStack_1<T>>>, item: T) = "SetDefault";
            inst fn SetDefault_T1(item: T) = "SetDefault";
            inst fn _ctor_Il2CppArray0(stack: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn _ctor_i32_i32_2(capacity: i32, rolloverSize: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_current() -> T;
            inst fn get_rolloverSize() -> i32;
            inst fn set_rolloverSize(value: i32);
        }
    }
}
