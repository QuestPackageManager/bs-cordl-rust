use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRManagerSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRManagerSettings", feature = "UnityEngine+XR+Management+XRManagerSettings")]
    class XRManagerSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_InitializationComplete: bool,
            pub m_RequiresSettingsUpdate: bool,
            pub m_AutomaticLoading: bool,
            pub m_AutomaticRunning: bool,
            pub m_Loaders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>,
            pub m_RegisteredLoaders: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>,
            pub _activeLoader_k__BackingField: __il::Gc<crate::UnityEngine::XR::Management::XRLoader>,
        }
        methods {
            inst fn ActiveLoaderAs<T>() -> T;
            inst fn Awake();
            inst fn CheckGraphicsAPICompatibility(loader: __il::Gc<crate::UnityEngine::XR::Management::XRLoader>) -> bool;
            inst fn DeinitializeLoader();
            inst fn InitializeLoader() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn InitializeLoaderSync();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn Start();
            inst fn StartSubsystems();
            inst fn StopSubsystems();
            inst fn TryAddLoader(loader: __il::Gc<crate::UnityEngine::XR::Management::XRLoader>, index: i32) -> bool;
            inst fn TryRemoveLoader(loader: __il::Gc<crate::UnityEngine::XR::Management::XRLoader>) -> bool;
            inst fn TrySetLoaders(reorderedLoaders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_activeLoader() -> __il::Gc<crate::UnityEngine::XR::Management::XRLoader>;
            inst fn get_activeLoaders() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>;
            inst fn get_automaticLoading() -> bool;
            inst fn get_automaticRunning() -> bool;
            inst fn get_currentLoaders() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>;
            inst fn get_isInitializationComplete() -> bool;
            inst fn get_loaders() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>;
            inst fn get_registeredLoaders() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>;
            inst fn set_activeLoader(value: __il::Gc<crate::UnityEngine::XR::Management::XRLoader>);
            inst fn set_automaticLoading(value: bool);
            inst fn set_automaticRunning(value: bool);
            inst fn set_currentLoaders(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::Management::XRLoader>>>);
        }
    }
}
