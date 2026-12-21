use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+Update")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "Update", feature = "UnityEngine+PlayerLoop+Update")]
    struct Update {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+PlayerLoop+Update+DirectorUpdate")]
            pub DirectorUpdate = crate::UnityEngine::PlayerLoop::Update_DirectorUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+Update+ScriptRunBehaviourUpdate")]
            pub ScriptRunBehaviourUpdate = crate::UnityEngine::PlayerLoop::Update_ScriptRunBehaviourUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+Update+ScriptRunDelayedDynamicFrameRate")]
            pub ScriptRunDelayedDynamicFrameRate = crate::UnityEngine::PlayerLoop::Update_ScriptRunDelayedDynamicFrameRate;
            #[cfg(feature = "UnityEngine+PlayerLoop+Update+ScriptRunDelayedTasks")]
            pub ScriptRunDelayedTasks = crate::UnityEngine::PlayerLoop::Update_ScriptRunDelayedTasks;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+Update+DirectorUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "Update/DirectorUpdate", feature = "UnityEngine+PlayerLoop+Update+DirectorUpdate")]
    struct Update_DirectorUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+Update+ScriptRunBehaviourUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "Update/ScriptRunBehaviourUpdate", feature = "UnityEngine+PlayerLoop+Update+ScriptRunBehaviourUpdate")]
    struct Update_ScriptRunBehaviourUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+Update+ScriptRunDelayedDynamicFrameRate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "Update/ScriptRunDelayedDynamicFrameRate", feature = "UnityEngine+PlayerLoop+Update+ScriptRunDelayedDynamicFrameRate")]
    struct Update_ScriptRunDelayedDynamicFrameRate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+Update+ScriptRunDelayedTasks")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "Update/ScriptRunDelayedTasks", feature = "UnityEngine+PlayerLoop+Update+ScriptRunDelayedTasks")]
    struct Update_ScriptRunDelayedTasks {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
