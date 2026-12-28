use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraEvent")]
    enum CameraEvent: i32 {
        BeforeDepthTexture = 0i32,
        AfterDepthTexture = 1i32,
        BeforeDepthNormalsTexture = 2i32,
        AfterDepthNormalsTexture = 3i32,
        BeforeGBuffer = 4i32,
        AfterGBuffer = 5i32,
        BeforeLighting = 6i32,
        AfterLighting = 7i32,
        BeforeFinalPass = 8i32,
        AfterFinalPass = 9i32,
        BeforeForwardOpaque = 10i32,
        AfterForwardOpaque = 11i32,
        BeforeImageEffectsOpaque = 12i32,
        AfterImageEffectsOpaque = 13i32,
        BeforeSkybox = 14i32,
        AfterSkybox = 15i32,
        BeforeForwardAlpha = 16i32,
        AfterForwardAlpha = 17i32,
        BeforeImageEffects = 18i32,
        AfterImageEffects = 19i32,
        AfterEverything = 20i32,
        BeforeReflections = 21i32,
        AfterReflections = 22i32,
        BeforeHaloAndLensFlares = 23i32,
        AfterHaloAndLensFlares = 24i32,
    }
}
