use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRLoader")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRLoader", feature = "UnityEngine+XR+Management+XRLoader")]
    class XRLoader: crate::UnityEngine::ScriptableObject, contract = XRLoader_Methods, marker = UnityObject {
        methods {
            virtual(7) fn Deinitialize() -> bool;
            abstract(8) fn GetLoadedSubsystem<T>() -> T;
            virtual(9) fn GetSupportedGraphicsDeviceTypes(buildingPlayer: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::GraphicsDeviceType>>;
            virtual(4) fn Initialize() -> bool;
            ctor fn New();
            virtual(5) fn Start() -> bool;
            virtual(6) fn Stop() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
