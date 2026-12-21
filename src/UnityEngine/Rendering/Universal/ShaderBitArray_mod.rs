use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderBitArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderBitArray", feature = "UnityEngine+Rendering+Universal+ShaderBitArray")]
    struct ShaderBitArray {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppArray<f32>>,
        }
        consts {
            k_BitsPerElement: i32 = 32i32;
            k_ElementMask: i32 = 31i32;
            k_ElementShift: i32 = 5i32;
        }
        methods {
            inst fn Clear();
            inst fn GetElementIndexAndBitOffset(index: i32, elemIndex: __il::ByRefMut<i32>, bitOffset: __il::ByRefMut<i32>);
            inst fn Resize(bitCount: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Item(index: i32) -> bool;
            inst fn get_bitCapacity() -> i32;
            inst fn get_data() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_elemLength() -> i32;
            inst fn set_Item(index: i32, value: bool);
        }
    }
}
