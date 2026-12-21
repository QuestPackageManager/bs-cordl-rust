use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate")]
    struct PostLateUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+AccessibilityLateUpdate")]
            pub AccessibilityLateUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_AccessibilityLateUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+BatchModeUpdate")]
            pub BatchModeUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_BatchModeUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ClearImmediateRenderers")]
            pub ClearImmediateRenderers = crate::UnityEngine::PlayerLoop::PostLateUpdate_ClearImmediateRenderers;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+DirectorLateUpdate")]
            pub DirectorLateUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_DirectorLateUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+DirectorRenderImage")]
            pub DirectorRenderImage = crate::UnityEngine::PlayerLoop::PostLateUpdate_DirectorRenderImage;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+EndGraphicsJobsAfterScriptLateUpdate")]
            pub EndGraphicsJobsAfterScriptLateUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_EndGraphicsJobsAfterScriptLateUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+EnlightenRuntimeUpdate")]
            pub EnlightenRuntimeUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_EnlightenRuntimeUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ExecuteGameCenterCallbacks")]
            pub ExecuteGameCenterCallbacks = crate::UnityEngine::PlayerLoop::PostLateUpdate_ExecuteGameCenterCallbacks;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+FinishFrameRendering")]
            pub FinishFrameRendering = crate::UnityEngine::PlayerLoop::PostLateUpdate_FinishFrameRendering;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+GUIClearEvents")]
            pub GUIClearEvents = crate::UnityEngine::PlayerLoop::PostLateUpdate_GUIClearEvents;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+GraphicsWarmupPreloadedShaders")]
            pub GraphicsWarmupPreloadedShaders = crate::UnityEngine::PlayerLoop::PostLateUpdate_GraphicsWarmupPreloadedShaders;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+InputEndFrame")]
            pub InputEndFrame = crate::UnityEngine::PlayerLoop::PostLateUpdate_InputEndFrame;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+MemoryFrameMaintenance")]
            pub MemoryFrameMaintenance = crate::UnityEngine::PlayerLoop::PostLateUpdate_MemoryFrameMaintenance;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ObjectDispatcherPostLateUpdate")]
            pub ObjectDispatcherPostLateUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_ObjectDispatcherPostLateUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ParticleSystemEndUpdateAll")]
            pub ParticleSystemEndUpdateAll = crate::UnityEngine::PlayerLoop::PostLateUpdate_ParticleSystemEndUpdateAll;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PhysicsSkinnedClothBeginUpdate")]
            pub PhysicsSkinnedClothBeginUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_PhysicsSkinnedClothBeginUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PhysicsSkinnedClothFinishUpdate")]
            pub PhysicsSkinnedClothFinishUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_PhysicsSkinnedClothFinishUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerEmitCanvasGeometry")]
            pub PlayerEmitCanvasGeometry = crate::UnityEngine::PlayerLoop::PostLateUpdate_PlayerEmitCanvasGeometry;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFrameComplete")]
            pub PlayerSendFrameComplete = crate::UnityEngine::PlayerLoop::PostLateUpdate_PlayerSendFrameComplete;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFramePostPresent")]
            pub PlayerSendFramePostPresent = crate::UnityEngine::PlayerLoop::PostLateUpdate_PlayerSendFramePostPresent;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFrameStarted")]
            pub PlayerSendFrameStarted = crate::UnityEngine::PlayerLoop::PostLateUpdate_PlayerSendFrameStarted;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerUpdateCanvases")]
            pub PlayerUpdateCanvases = crate::UnityEngine::PlayerLoop::PostLateUpdate_PlayerUpdateCanvases;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+PresentAfterDraw")]
            pub PresentAfterDraw = crate::UnityEngine::PlayerLoop::PostLateUpdate_PresentAfterDraw;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ProcessWebSendMessages")]
            pub ProcessWebSendMessages = crate::UnityEngine::PlayerLoop::PostLateUpdate_ProcessWebSendMessages;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ProfilerEndFrame")]
            pub ProfilerEndFrame = crate::UnityEngine::PlayerLoop::PostLateUpdate_ProfilerEndFrame;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ProfilerSynchronizeStats")]
            pub ProfilerSynchronizeStats = crate::UnityEngine::PlayerLoop::PostLateUpdate_ProfilerSynchronizeStats;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+RenderAs2DUpdate")]
            pub RenderAs2DUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_RenderAs2DUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ResetInputAxis")]
            pub ResetInputAxis = crate::UnityEngine::PlayerLoop::PostLateUpdate_ResetInputAxis;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ScriptRunDelayedDynamicFrameRate")]
            pub ScriptRunDelayedDynamicFrameRate = crate::UnityEngine::PlayerLoop::PostLateUpdate_ScriptRunDelayedDynamicFrameRate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ShaderHandleErrors")]
            pub ShaderHandleErrors = crate::UnityEngine::PlayerLoop::PostLateUpdate_ShaderHandleErrors;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+SortingGroupsUpdate")]
            pub SortingGroupsUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_SortingGroupsUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+ThreadedLoadingDebug")]
            pub ThreadedLoadingDebug = crate::UnityEngine::PlayerLoop::PostLateUpdate_ThreadedLoadingDebug;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+TriggerEndOfFrameCallbacks")]
            pub TriggerEndOfFrameCallbacks = crate::UnityEngine::PlayerLoop::PostLateUpdate_TriggerEndOfFrameCallbacks;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UIElementsRenderBatchModeOffscreen")]
            pub UIElementsRenderBatchModeOffscreen = crate::UnityEngine::PlayerLoop::PostLateUpdate_UIElementsRenderBatchModeOffscreen;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UIElementsRepaintPanels")]
            pub UIElementsRepaintPanels = crate::UnityEngine::PlayerLoop::PostLateUpdate_UIElementsRepaintPanels;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateAllRenderers")]
            pub UpdateAllRenderers = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateAllRenderers;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateAllSkinnedMeshes")]
            pub UpdateAllSkinnedMeshes = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateAllSkinnedMeshes;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateAudio")]
            pub UpdateAudio = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateAudio;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateCanvasRectTransform")]
            pub UpdateCanvasRectTransform = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateCanvasRectTransform;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateCaptureScreenshot")]
            pub UpdateCaptureScreenshot = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateCaptureScreenshot;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateCustomRenderTextures")]
            pub UpdateCustomRenderTextures = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateCustomRenderTextures;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateLightProbeProxyVolumes")]
            pub UpdateLightProbeProxyVolumes = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateLightProbeProxyVolumes;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateRectTransform")]
            pub UpdateRectTransform = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateRectTransform;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateResolution")]
            pub UpdateResolution = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateResolution;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateSubstance")]
            pub UpdateSubstance = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateSubstance;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateVideo")]
            pub UpdateVideo = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateVideo;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateVideoTextures")]
            pub UpdateVideoTextures = crate::UnityEngine::PlayerLoop::PostLateUpdate_UpdateVideoTextures;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+VFXUpdate")]
            pub VFXUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_VFXUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+XRPostLateUpdate")]
            pub XRPostLateUpdate = crate::UnityEngine::PlayerLoop::PostLateUpdate_XRPostLateUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+XRPostPresent")]
            pub XRPostPresent = crate::UnityEngine::PlayerLoop::PostLateUpdate_XRPostPresent;
            #[cfg(feature = "UnityEngine+PlayerLoop+PostLateUpdate+XRPreEndFrame")]
            pub XRPreEndFrame = crate::UnityEngine::PlayerLoop::PostLateUpdate_XRPreEndFrame;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+AccessibilityLateUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/AccessibilityLateUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+AccessibilityLateUpdate")]
    struct PostLateUpdate_AccessibilityLateUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+BatchModeUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/BatchModeUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+BatchModeUpdate")]
    struct PostLateUpdate_BatchModeUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ClearImmediateRenderers")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ClearImmediateRenderers", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ClearImmediateRenderers")]
    struct PostLateUpdate_ClearImmediateRenderers, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+DirectorLateUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/DirectorLateUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+DirectorLateUpdate")]
    struct PostLateUpdate_DirectorLateUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+DirectorRenderImage")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/DirectorRenderImage", feature = "UnityEngine+PlayerLoop+PostLateUpdate+DirectorRenderImage")]
    struct PostLateUpdate_DirectorRenderImage, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+EndGraphicsJobsAfterScriptLateUpdate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/EndGraphicsJobsAfterScriptLateUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+EndGraphicsJobsAfterScriptLateUpdate")]
    struct PostLateUpdate_EndGraphicsJobsAfterScriptLateUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+EnlightenRuntimeUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/EnlightenRuntimeUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+EnlightenRuntimeUpdate")]
    struct PostLateUpdate_EnlightenRuntimeUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ExecuteGameCenterCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ExecuteGameCenterCallbacks", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ExecuteGameCenterCallbacks")]
    struct PostLateUpdate_ExecuteGameCenterCallbacks, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+FinishFrameRendering")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/FinishFrameRendering", feature = "UnityEngine+PlayerLoop+PostLateUpdate+FinishFrameRendering")]
    struct PostLateUpdate_FinishFrameRendering, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+GUIClearEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/GUIClearEvents", feature = "UnityEngine+PlayerLoop+PostLateUpdate+GUIClearEvents")]
    struct PostLateUpdate_GUIClearEvents, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+GraphicsWarmupPreloadedShaders")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/GraphicsWarmupPreloadedShaders", feature = "UnityEngine+PlayerLoop+PostLateUpdate+GraphicsWarmupPreloadedShaders")]
    struct PostLateUpdate_GraphicsWarmupPreloadedShaders, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+InputEndFrame")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/InputEndFrame", feature = "UnityEngine+PlayerLoop+PostLateUpdate+InputEndFrame")]
    struct PostLateUpdate_InputEndFrame, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+MemoryFrameMaintenance")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/MemoryFrameMaintenance", feature = "UnityEngine+PlayerLoop+PostLateUpdate+MemoryFrameMaintenance")]
    struct PostLateUpdate_MemoryFrameMaintenance, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ObjectDispatcherPostLateUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ObjectDispatcherPostLateUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ObjectDispatcherPostLateUpdate")]
    struct PostLateUpdate_ObjectDispatcherPostLateUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ParticleSystemEndUpdateAll")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ParticleSystemEndUpdateAll", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ParticleSystemEndUpdateAll")]
    struct PostLateUpdate_ParticleSystemEndUpdateAll, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PhysicsSkinnedClothBeginUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PhysicsSkinnedClothBeginUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PhysicsSkinnedClothBeginUpdate")]
    struct PostLateUpdate_PhysicsSkinnedClothBeginUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PhysicsSkinnedClothFinishUpdate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PhysicsSkinnedClothFinishUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PhysicsSkinnedClothFinishUpdate")]
    struct PostLateUpdate_PhysicsSkinnedClothFinishUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PlayerEmitCanvasGeometry")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PlayerEmitCanvasGeometry", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerEmitCanvasGeometry")]
    struct PostLateUpdate_PlayerEmitCanvasGeometry, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFrameComplete")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PlayerSendFrameComplete", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFrameComplete")]
    struct PostLateUpdate_PlayerSendFrameComplete, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFramePostPresent")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PlayerSendFramePostPresent", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFramePostPresent")]
    struct PostLateUpdate_PlayerSendFramePostPresent, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFrameStarted")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PlayerSendFrameStarted", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerSendFrameStarted")]
    struct PostLateUpdate_PlayerSendFrameStarted, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PlayerUpdateCanvases")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PlayerUpdateCanvases", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PlayerUpdateCanvases")]
    struct PostLateUpdate_PlayerUpdateCanvases, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+PresentAfterDraw")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/PresentAfterDraw", feature = "UnityEngine+PlayerLoop+PostLateUpdate+PresentAfterDraw")]
    struct PostLateUpdate_PresentAfterDraw, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ProcessWebSendMessages")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ProcessWebSendMessages", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ProcessWebSendMessages")]
    struct PostLateUpdate_ProcessWebSendMessages, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ProfilerEndFrame")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ProfilerEndFrame", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ProfilerEndFrame")]
    struct PostLateUpdate_ProfilerEndFrame, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ProfilerSynchronizeStats")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ProfilerSynchronizeStats", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ProfilerSynchronizeStats")]
    struct PostLateUpdate_ProfilerSynchronizeStats, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+RenderAs2DUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/RenderAs2DUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+RenderAs2DUpdate")]
    struct PostLateUpdate_RenderAs2DUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ResetInputAxis")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ResetInputAxis", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ResetInputAxis")]
    struct PostLateUpdate_ResetInputAxis, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ScriptRunDelayedDynamicFrameRate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ScriptRunDelayedDynamicFrameRate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ScriptRunDelayedDynamicFrameRate")]
    struct PostLateUpdate_ScriptRunDelayedDynamicFrameRate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ShaderHandleErrors")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ShaderHandleErrors", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ShaderHandleErrors")]
    struct PostLateUpdate_ShaderHandleErrors, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+SortingGroupsUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/SortingGroupsUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+SortingGroupsUpdate")]
    struct PostLateUpdate_SortingGroupsUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+ThreadedLoadingDebug")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/ThreadedLoadingDebug", feature = "UnityEngine+PlayerLoop+PostLateUpdate+ThreadedLoadingDebug")]
    struct PostLateUpdate_ThreadedLoadingDebug, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+TriggerEndOfFrameCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/TriggerEndOfFrameCallbacks", feature = "UnityEngine+PlayerLoop+PostLateUpdate+TriggerEndOfFrameCallbacks")]
    struct PostLateUpdate_TriggerEndOfFrameCallbacks, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UIElementsRenderBatchModeOffscreen"
)]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UIElementsRenderBatchModeOffscreen", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UIElementsRenderBatchModeOffscreen")]
    struct PostLateUpdate_UIElementsRenderBatchModeOffscreen, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UIElementsRepaintPanels")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UIElementsRepaintPanels", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UIElementsRepaintPanels")]
    struct PostLateUpdate_UIElementsRepaintPanels, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateAllRenderers")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateAllRenderers", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateAllRenderers")]
    struct PostLateUpdate_UpdateAllRenderers, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateAllSkinnedMeshes")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateAllSkinnedMeshes", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateAllSkinnedMeshes")]
    struct PostLateUpdate_UpdateAllSkinnedMeshes, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateAudio")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateAudio", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateAudio")]
    struct PostLateUpdate_UpdateAudio, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateCanvasRectTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateCanvasRectTransform", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateCanvasRectTransform")]
    struct PostLateUpdate_UpdateCanvasRectTransform, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateCaptureScreenshot")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateCaptureScreenshot", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateCaptureScreenshot")]
    struct PostLateUpdate_UpdateCaptureScreenshot, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateCustomRenderTextures")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateCustomRenderTextures", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateCustomRenderTextures")]
    struct PostLateUpdate_UpdateCustomRenderTextures, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateLightProbeProxyVolumes")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateLightProbeProxyVolumes", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateLightProbeProxyVolumes")]
    struct PostLateUpdate_UpdateLightProbeProxyVolumes, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateRectTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateRectTransform", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateRectTransform")]
    struct PostLateUpdate_UpdateRectTransform, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateResolution")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateResolution", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateResolution")]
    struct PostLateUpdate_UpdateResolution, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateSubstance")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateSubstance", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateSubstance")]
    struct PostLateUpdate_UpdateSubstance, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateVideo")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateVideo", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateVideo")]
    struct PostLateUpdate_UpdateVideo, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+UpdateVideoTextures")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/UpdateVideoTextures", feature = "UnityEngine+PlayerLoop+PostLateUpdate+UpdateVideoTextures")]
    struct PostLateUpdate_UpdateVideoTextures, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+VFXUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/VFXUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+VFXUpdate")]
    struct PostLateUpdate_VFXUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+XRPostLateUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/XRPostLateUpdate", feature = "UnityEngine+PlayerLoop+PostLateUpdate+XRPostLateUpdate")]
    struct PostLateUpdate_XRPostLateUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+XRPostPresent")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/XRPostPresent", feature = "UnityEngine+PlayerLoop+PostLateUpdate+XRPostPresent")]
    struct PostLateUpdate_XRPostPresent, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+PostLateUpdate+XRPreEndFrame")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "PostLateUpdate/XRPreEndFrame", feature = "UnityEngine+PlayerLoop+PostLateUpdate+XRPreEndFrame")]
    struct PostLateUpdate_XRPreEndFrame, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
