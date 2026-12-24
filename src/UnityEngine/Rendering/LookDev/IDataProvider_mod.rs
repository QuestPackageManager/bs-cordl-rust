use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LookDev+IDataProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.LookDev", "IDataProvider", feature = "UnityEngine+Rendering+LookDev+IDataProvider")]
    interface IDataProvider, contract = IDataProvider_Methods {
        methods {
            virtual(7) fn Cleanup(SRI: __il::Gc<crate::UnityEngine::Rendering::LookDev::StageRuntimeInterface>);
            virtual(0) fn FirstInitScene(stage: __il::Gc<crate::UnityEngine::Rendering::LookDev::StageRuntimeInterface>);
            virtual(4) fn GetShadowMask(output: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>, stage: __il::Gc<crate::UnityEngine::Rendering::LookDev::StageRuntimeInterface>);
            virtual(5) fn OnBeginRendering(stage: __il::Gc<crate::UnityEngine::Rendering::LookDev::StageRuntimeInterface>);
            virtual(6) fn OnEndRendering(stage: __il::Gc<crate::UnityEngine::Rendering::LookDev::StageRuntimeInterface>);
            virtual(3) fn UpdateDebugMode(debugIndex: i32);
            virtual(1) fn UpdateSky(camera: __il::Gc<crate::UnityEngine::Camera>, sky: crate::UnityEngine::Rendering::LookDev::Sky, stage: __il::Gc<crate::UnityEngine::Rendering::LookDev::StageRuntimeInterface>);
            virtual(2) fn get_supportedDebugModes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
