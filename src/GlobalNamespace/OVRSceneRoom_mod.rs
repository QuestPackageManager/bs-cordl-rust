use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneRoom")]
cordl_type! {
    #[il2cpp("", "OVRSceneRoom", feature = "OVRSceneRoom")]
    class OVRSceneRoom: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IOVRSceneComponent,
        }
        fields {
            pub _Floor_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRScenePlane>,
            pub _Ceiling_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRScenePlane>,
            pub _Walls_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRScenePlane>>>,
            pub _sceneAnchor: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>,
            pub _sceneManager: __il::Gc<crate::GlobalNamespace::OVRSceneManager>,
            pub _uuid: crate::System::Guid,
        }
        methods {
            inst fn Awake();
            inst fn IOVRSceneComponent_Initialize() = "IOVRSceneComponent.Initialize";
            inst fn LoadRoom(floor: crate::System::Guid, ceiling: crate::System::Guid, walls: __il::Gc<__il::Il2CppArray<crate::System::Guid>>) -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn Log(message: __il::Gc<__il::Il2CppString>);
            inst fn LogError(message: __il::Gc<__il::Il2CppString>);
            inst fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnDestroy();
            static fn _LoadRoom_g__GetPlane_19_1(uuid: crate::System::Guid) -> __il::Gc<crate::GlobalNamespace::OVRScenePlane> = "<LoadRoom>g__GetPlane|19_1";
            static fn _LoadRoom_g__TryGetPlane_19_0(uuid: crate::System::Guid, plane: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::OVRScenePlane>>) -> bool = "<LoadRoom>g__TryGetPlane|19_0";
            inst fn _ctor() = ".ctor";
            inst fn get_Ceiling() -> __il::Gc<crate::GlobalNamespace::OVRScenePlane>;
            inst fn get_Floor() -> __il::Gc<crate::GlobalNamespace::OVRScenePlane>;
            inst fn get_Walls() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRScenePlane>>>;
            inst fn set_Ceiling(value: __il::Gc<crate::GlobalNamespace::OVRScenePlane>);
            inst fn set_Floor(value: __il::Gc<crate::GlobalNamespace::OVRScenePlane>);
            inst fn set_Walls(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRScenePlane>>>);
        }
    }
}
