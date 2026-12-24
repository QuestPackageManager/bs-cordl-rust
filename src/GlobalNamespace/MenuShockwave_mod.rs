use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuShockwave")]
cordl_type! {
    #[il2cpp("", "MenuShockwave", feature = "MenuShockwave")]
    class MenuShockwave: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _shockwavePS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _vrPointer: __il::Gc<crate::VRUIControls::VRPointer>,
            pub _buttonClickEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::Signal>>>,
            pub _shockwavePSEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
        }
        methods {
            inst fn Awake();
            inst fn HandleButtonClickEvent();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SpawnShockwave(pos: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
