use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GL")]
cordl_type! {
    #[il2cpp("UnityEngine", "GL", feature = "UnityEngine+GL")]
    class GL: __il::Il2CppObject {
        methods {
            static fn Begin(mode: i32);
            static fn Clear__cordl_bool__cordl_bool_Color1(clearDepth: bool, clearColor: bool, backgroundColor: crate::UnityEngine::Color) = "Clear";
            static fn Clear_f32_0(clearDepth: bool, clearColor: bool, backgroundColor: crate::UnityEngine::Color, depth: f32) = "Clear";
            static fn Color(c: crate::UnityEngine::Color);
            static fn End();
            static fn Flush();
            static fn GLClear(clearDepth: bool, clearColor: bool, backgroundColor: crate::UnityEngine::Color, depth: f32);
            static fn GLClear_Injected(clearDepth: bool, clearColor: bool, backgroundColor: __il::ByRef<crate::UnityEngine::Color>, depth: f32);
            static fn GLIssuePluginEvent(callback: crate::System::IntPtr, eventID: i32);
            static fn GLLoadPixelMatrixScript(left: f32, right: f32, bottom: f32, top: f32);
            static fn GetGPUProjectionMatrix(proj: crate::UnityEngine::Matrix4x4, renderIntoTexture: bool) -> crate::UnityEngine::Matrix4x4;
            static fn GetGPUProjectionMatrix_Injected(proj: __il::ByRef<crate::UnityEngine::Matrix4x4>, renderIntoTexture: bool, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn ImmediateColor(r: f32, g: f32, b: f32, a: f32);
            static fn IssuePluginEvent(callback: crate::System::IntPtr, eventID: i32);
            static fn LoadOrtho();
            static fn LoadPixelMatrix(left: f32, right: f32, bottom: f32, top: f32);
            static fn LoadProjectionMatrix(mat: crate::UnityEngine::Matrix4x4);
            static fn LoadProjectionMatrix_Injected(mat: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            static fn PopMatrix();
            static fn PushMatrix();
            static fn SetViewMatrix(m: crate::UnityEngine::Matrix4x4);
            static fn SetViewMatrix_Injected(m: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            static fn TexCoord2(x: f32, y: f32);
            static fn TexCoord3(x: f32, y: f32, z: f32);
            static fn Vertex3(x: f32, y: f32, z: f32);
            static fn Viewport(pixelRect: crate::UnityEngine::Rect);
            static fn Viewport_Injected(pixelRect: __il::ByRef<crate::UnityEngine::Rect>);
            static fn get_invertCulling() -> bool;
            static fn get_sRGBWrite() -> bool;
            static fn get_wireframe() -> bool;
            static fn set_invertCulling(value: bool);
            static fn set_modelview(value: crate::UnityEngine::Matrix4x4);
            static fn set_sRGBWrite(value: bool);
        }
    }
}
