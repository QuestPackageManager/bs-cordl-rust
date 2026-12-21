use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderData", feature = "UnityEngine+Rendering+Universal+ShaderData")]
    class ShaderData: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_LightDataBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_LightIndicesBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_AdditionalLightShadowParamsStructuredBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_AdditionalLightShadowSliceMatricesStructuredBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
        }
        methods {
            inst fn Dispose();
            inst fn DisposeBuffer(buffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::ComputeBuffer>>);
            inst fn GetAdditionalLightShadowParamsStructuredBuffer(_cordl_size: i32) -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            inst fn GetAdditionalLightShadowSliceMatricesStructuredBuffer(_cordl_size: i32) -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            inst fn GetLightDataBuffer(_cordl_size: i32) -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            inst fn GetLightIndicesBuffer(_cordl_size: i32) -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            inst fn GetOrUpdateBuffer<T>(buffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::ComputeBuffer>>, _cordl_size: i32) -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ShaderData>;
        }
    }
}
