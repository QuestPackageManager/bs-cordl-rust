use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ConstantBufferBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ConstantBufferBase", feature = "UnityEngine+Rendering+ConstantBufferBase")]
    class ConstantBufferBase: __il::Il2CppObject, contract = ConstantBufferBase_Methods {
        methods {
            ctor fn New();
            abstract(4) fn Release();
            inst fn _ctor() = ".ctor";
        }
    }
}
