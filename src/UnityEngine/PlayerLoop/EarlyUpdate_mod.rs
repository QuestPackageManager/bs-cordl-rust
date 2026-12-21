use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate")]
    struct EarlyUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ARCoreUpdate")]
            pub ARCoreUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_ARCoreUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+AnalyticsCoreStatsUpdate")]
            pub AnalyticsCoreStatsUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_AnalyticsCoreStatsUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ClearIntermediateRenderers")]
            pub ClearIntermediateRenderers = crate::UnityEngine::PlayerLoop::EarlyUpdate_ClearIntermediateRenderers;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ClearLines")]
            pub ClearLines = crate::UnityEngine::PlayerLoop::EarlyUpdate_ClearLines;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+DeliverIosPlatformEvents")]
            pub DeliverIosPlatformEvents = crate::UnityEngine::PlayerLoop::EarlyUpdate_DeliverIosPlatformEvents;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+DispatchEventQueueEvents")]
            pub DispatchEventQueueEvents = crate::UnityEngine::PlayerLoop::EarlyUpdate_DispatchEventQueueEvents;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ExecuteMainThreadJobs")]
            pub ExecuteMainThreadJobs = crate::UnityEngine::PlayerLoop::EarlyUpdate_ExecuteMainThreadJobs;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+GpuTimestamp")]
            pub GpuTimestamp = crate::UnityEngine::PlayerLoop::EarlyUpdate_GpuTimestamp;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+PerformanceAnalyticsUpdate")]
            pub PerformanceAnalyticsUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_PerformanceAnalyticsUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+Physics2DEarlyUpdate")]
            pub Physics2DEarlyUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_Physics2DEarlyUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+PhysicsResetInterpolatedTransformPosition")]
            pub PhysicsResetInterpolatedTransformPosition = crate::UnityEngine::PlayerLoop::EarlyUpdate_PhysicsResetInterpolatedTransformPosition;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+PlayerCleanupCachedData")]
            pub PlayerCleanupCachedData = crate::UnityEngine::PlayerLoop::EarlyUpdate_PlayerCleanupCachedData;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+PollHtcsPlayerConnection")]
            pub PollHtcsPlayerConnection = crate::UnityEngine::PlayerLoop::EarlyUpdate_PollHtcsPlayerConnection;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+PollPlayerConnection")]
            pub PollPlayerConnection = crate::UnityEngine::PlayerLoop::EarlyUpdate_PollPlayerConnection;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+PresentBeforeUpdate")]
            pub PresentBeforeUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_PresentBeforeUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ProcessMouseInWindow")]
            pub ProcessMouseInWindow = crate::UnityEngine::PlayerLoop::EarlyUpdate_ProcessMouseInWindow;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ProcessRemoteInput")]
            pub ProcessRemoteInput = crate::UnityEngine::PlayerLoop::EarlyUpdate_ProcessRemoteInput;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+RendererNotifyInvisible")]
            pub RendererNotifyInvisible = crate::UnityEngine::PlayerLoop::EarlyUpdate_RendererNotifyInvisible;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ResetFrameStatsAfterPresent")]
            pub ResetFrameStatsAfterPresent = crate::UnityEngine::PlayerLoop::EarlyUpdate_ResetFrameStatsAfterPresent;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+ScriptRunDelayedStartupFrame")]
            pub ScriptRunDelayedStartupFrame = crate::UnityEngine::PlayerLoop::EarlyUpdate_ScriptRunDelayedStartupFrame;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+SpriteAtlasManagerUpdate")]
            pub SpriteAtlasManagerUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_SpriteAtlasManagerUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+TangoUpdate")]
            pub TangoUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_TangoUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UnityWebRequestUpdate")]
            pub UnityWebRequestUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_UnityWebRequestUpdate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateAsyncInstantiate")]
            pub UpdateAsyncInstantiate = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateAsyncInstantiate;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateAsyncReadbackManager")]
            pub UpdateAsyncReadbackManager = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateAsyncReadbackManager;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateCanvasRectTransform")]
            pub UpdateCanvasRectTransform = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateCanvasRectTransform;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateContentLoading")]
            pub UpdateContentLoading = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateContentLoading;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateInputManager")]
            pub UpdateInputManager = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateInputManager;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateKinect")]
            pub UpdateKinect = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateKinect;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateMainGameViewRect")]
            pub UpdateMainGameViewRect = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateMainGameViewRect;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdatePreloading")]
            pub UpdatePreloading = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdatePreloading;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateStreamingManager")]
            pub UpdateStreamingManager = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateStreamingManager;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateTextureStreamingManager")]
            pub UpdateTextureStreamingManager = crate::UnityEngine::PlayerLoop::EarlyUpdate_UpdateTextureStreamingManager;
            #[cfg(feature = "UnityEngine+PlayerLoop+EarlyUpdate+XRUpdate")]
            pub XRUpdate = crate::UnityEngine::PlayerLoop::EarlyUpdate_XRUpdate;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ARCoreUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ARCoreUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ARCoreUpdate")]
    struct EarlyUpdate_ARCoreUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+AnalyticsCoreStatsUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/AnalyticsCoreStatsUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+AnalyticsCoreStatsUpdate")]
    struct EarlyUpdate_AnalyticsCoreStatsUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ClearIntermediateRenderers")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ClearIntermediateRenderers", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ClearIntermediateRenderers")]
    struct EarlyUpdate_ClearIntermediateRenderers {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ClearLines")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ClearLines", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ClearLines")]
    struct EarlyUpdate_ClearLines {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+DeliverIosPlatformEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/DeliverIosPlatformEvents", feature = "UnityEngine+PlayerLoop+EarlyUpdate+DeliverIosPlatformEvents")]
    struct EarlyUpdate_DeliverIosPlatformEvents {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+DispatchEventQueueEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/DispatchEventQueueEvents", feature = "UnityEngine+PlayerLoop+EarlyUpdate+DispatchEventQueueEvents")]
    struct EarlyUpdate_DispatchEventQueueEvents {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ExecuteMainThreadJobs")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ExecuteMainThreadJobs", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ExecuteMainThreadJobs")]
    struct EarlyUpdate_ExecuteMainThreadJobs {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+GpuTimestamp")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/GpuTimestamp", feature = "UnityEngine+PlayerLoop+EarlyUpdate+GpuTimestamp")]
    struct EarlyUpdate_GpuTimestamp {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+PerformanceAnalyticsUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/PerformanceAnalyticsUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+PerformanceAnalyticsUpdate")]
    struct EarlyUpdate_PerformanceAnalyticsUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+Physics2DEarlyUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/Physics2DEarlyUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+Physics2DEarlyUpdate")]
    struct EarlyUpdate_Physics2DEarlyUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+PhysicsResetInterpolatedTransformPosition"
)]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/PhysicsResetInterpolatedTransformPosition", feature = "UnityEngine+PlayerLoop+EarlyUpdate+PhysicsResetInterpolatedTransformPosition")]
    struct EarlyUpdate_PhysicsResetInterpolatedTransformPosition {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+PlayerCleanupCachedData")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/PlayerCleanupCachedData", feature = "UnityEngine+PlayerLoop+EarlyUpdate+PlayerCleanupCachedData")]
    struct EarlyUpdate_PlayerCleanupCachedData {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+PollHtcsPlayerConnection")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/PollHtcsPlayerConnection", feature = "UnityEngine+PlayerLoop+EarlyUpdate+PollHtcsPlayerConnection")]
    struct EarlyUpdate_PollHtcsPlayerConnection {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+PollPlayerConnection")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/PollPlayerConnection", feature = "UnityEngine+PlayerLoop+EarlyUpdate+PollPlayerConnection")]
    struct EarlyUpdate_PollPlayerConnection {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+PresentBeforeUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/PresentBeforeUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+PresentBeforeUpdate")]
    struct EarlyUpdate_PresentBeforeUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ProcessMouseInWindow")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ProcessMouseInWindow", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ProcessMouseInWindow")]
    struct EarlyUpdate_ProcessMouseInWindow {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ProcessRemoteInput")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ProcessRemoteInput", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ProcessRemoteInput")]
    struct EarlyUpdate_ProcessRemoteInput {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+RendererNotifyInvisible")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/RendererNotifyInvisible", feature = "UnityEngine+PlayerLoop+EarlyUpdate+RendererNotifyInvisible")]
    struct EarlyUpdate_RendererNotifyInvisible {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ResetFrameStatsAfterPresent")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ResetFrameStatsAfterPresent", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ResetFrameStatsAfterPresent")]
    struct EarlyUpdate_ResetFrameStatsAfterPresent {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+ScriptRunDelayedStartupFrame")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/ScriptRunDelayedStartupFrame", feature = "UnityEngine+PlayerLoop+EarlyUpdate+ScriptRunDelayedStartupFrame")]
    struct EarlyUpdate_ScriptRunDelayedStartupFrame {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+SpriteAtlasManagerUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/SpriteAtlasManagerUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+SpriteAtlasManagerUpdate")]
    struct EarlyUpdate_SpriteAtlasManagerUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+TangoUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/TangoUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+TangoUpdate")]
    struct EarlyUpdate_TangoUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UnityWebRequestUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UnityWebRequestUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UnityWebRequestUpdate")]
    struct EarlyUpdate_UnityWebRequestUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateAsyncInstantiate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateAsyncInstantiate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateAsyncInstantiate")]
    struct EarlyUpdate_UpdateAsyncInstantiate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateAsyncReadbackManager")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateAsyncReadbackManager", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateAsyncReadbackManager")]
    struct EarlyUpdate_UpdateAsyncReadbackManager {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateCanvasRectTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateCanvasRectTransform", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateCanvasRectTransform")]
    struct EarlyUpdate_UpdateCanvasRectTransform {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateContentLoading")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateContentLoading", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateContentLoading")]
    struct EarlyUpdate_UpdateContentLoading {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateInputManager")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateInputManager", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateInputManager")]
    struct EarlyUpdate_UpdateInputManager {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateKinect")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateKinect", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateKinect")]
    struct EarlyUpdate_UpdateKinect {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateMainGameViewRect")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateMainGameViewRect", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateMainGameViewRect")]
    struct EarlyUpdate_UpdateMainGameViewRect {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdatePreloading")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdatePreloading", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdatePreloading")]
    struct EarlyUpdate_UpdatePreloading {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateStreamingManager")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateStreamingManager", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateStreamingManager")]
    struct EarlyUpdate_UpdateStreamingManager {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+UpdateTextureStreamingManager")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/UpdateTextureStreamingManager", feature = "UnityEngine+PlayerLoop+EarlyUpdate+UpdateTextureStreamingManager")]
    struct EarlyUpdate_UpdateTextureStreamingManager {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+EarlyUpdate+XRUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "EarlyUpdate/XRUpdate", feature = "UnityEngine+PlayerLoop+EarlyUpdate+XRUpdate")]
    struct EarlyUpdate_XRUpdate {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
