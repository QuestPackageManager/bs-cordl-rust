use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassNonLightPass")]
cordl_type! {
    #[il2cpp("", "BloomPrePassNonLightPass", feature = "BloomPrePassNonLightPass")]
    class BloomPrePassNonLightPass: crate::UnityEngine::MonoBehaviour, contract = BloomPrePassNonLightPass_Methods, marker = UnityObject {
        fields {
            pub _executionTimeType: crate::GlobalNamespace::BloomPrePassNonLightPass_ExecutionTimeType,
            pub _registeredExecutionTimeType: crate::GlobalNamespace::BloomPrePassNonLightPass_ExecutionTimeType,
        }
        types {
            #[cfg(feature = "BloomPrePassNonLightPass+ExecutionTimeType")]
            pub ExecutionTimeType = crate::GlobalNamespace::BloomPrePassNonLightPass_ExecutionTimeType;
        }
        methods {
            ctor fn New();
            virtual(5) fn OnDisable();
            virtual(4) fn OnEnable();
            virtual(6) fn OnValidate();
            inst fn Register();
            abstract(7) fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn Unregister();
            inst fn _ctor() = ".ctor";
            static fn get_bloomPrePassAfterBlurList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BloomPrePassNonLightPass>>>;
            static fn get_bloomPrePassBeforeBlurList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BloomPrePassNonLightPass>>>;
            inst fn get_executionTimeType() -> crate::GlobalNamespace::BloomPrePassNonLightPass_ExecutionTimeType;
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassNonLightPass+ExecutionTimeType")]
cordl_type! {
    #[il2cpp("", "BloomPrePassNonLightPass/ExecutionTimeType")]
    enum BloomPrePassNonLightPass_ExecutionTimeType: i32 {
        AfterBlur = 2i32,
        BeforeBlur = 1i32,
        None = 0i32,
    }
}
