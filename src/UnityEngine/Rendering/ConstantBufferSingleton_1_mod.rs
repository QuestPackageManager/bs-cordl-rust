use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ConstantBufferSingleton_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ConstantBufferSingleton`1", feature = "UnityEngine+Rendering+ConstantBufferSingleton_1")]
    class ConstantBufferSingleton_1<CBType>: crate::UnityEngine::Rendering::ConstantBuffer_1<CBType> {
        methods {
            ctor fn New();
            virtual(4) fn Release();
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::ConstantBufferSingleton_1<CBType>>;
            static fn set_instance(value: __il::Gc<crate::UnityEngine::Rendering::ConstantBufferSingleton_1<CBType>>);
        }
    }
}
