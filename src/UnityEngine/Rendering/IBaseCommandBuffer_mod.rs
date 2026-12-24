use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IBaseCommandBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IBaseCommandBuffer", feature = "UnityEngine+Rendering+IBaseCommandBuffer")]
    interface IBaseCommandBuffer, contract = IBaseCommandBuffer_Methods {
        methods {
            virtual(31) fn BeginSample_CustomSampler1(sampler: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>) = "BeginSample";
            virtual(29) fn BeginSample_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = "BeginSample";
            virtual(33) fn BeginSample_ProfilerMarker2(marker: crate::Unity::Profiling::ProfilerMarker) = "BeginSample";
            virtual(15) fn DisableKeyword_ByRef0(keyword: __il::ByRef<crate::UnityEngine::Rendering::GlobalKeyword>) = "DisableKeyword";
            virtual(17) fn DisableKeyword_ComputeShader_ByRef2(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>) = "DisableKeyword";
            virtual(16) fn DisableKeyword_Material_ByRef1(material: __il::Gc<crate::UnityEngine::Material>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>) = "DisableKeyword";
            virtual(3) fn DisableScissorRect();
            virtual(14) fn DisableShaderKeyword(keyword: __il::Gc<__il::Il2CppString>);
            virtual(11) fn EnableKeyword_ByRef0(keyword: __il::ByRef<crate::UnityEngine::Rendering::GlobalKeyword>) = "EnableKeyword";
            virtual(13) fn EnableKeyword_ComputeShader_ByRef2(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>) = "EnableKeyword";
            virtual(12) fn EnableKeyword_Material_ByRef1(material: __il::Gc<crate::UnityEngine::Material>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>) = "EnableKeyword";
            virtual(2) fn EnableScissorRect(scissor: crate::UnityEngine::Rect);
            virtual(10) fn EnableShaderKeyword(keyword: __il::Gc<__il::Il2CppString>);
            virtual(32) fn EndSample_CustomSampler1(sampler: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>) = "EndSample";
            virtual(30) fn EndSample_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = "EndSample";
            virtual(34) fn EndSample_ProfilerMarker2(marker: crate::Unity::Profiling::ProfilerMarker) = "EndSample";
            virtual(35) fn IncrementUpdateCount(dest: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            virtual(37) fn InvokeOnRenderObjectCallbacks();
            virtual(69) fn IssuePluginCustomBlit(callback: crate::System::IntPtr, command: u32, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, dest: crate::UnityEngine::Rendering::RenderTargetIdentifier, commandParam: u32, commandFlags: u32);
            virtual(70) fn IssuePluginCustomTextureUpdateV2(callback: crate::System::IntPtr, targetTexture: __il::Gc<crate::UnityEngine::Texture>, userData: u32);
            virtual(67) fn IssuePluginEvent(callback: crate::System::IntPtr, eventID: i32);
            virtual(68) fn IssuePluginEventAndData(callback: crate::System::IntPtr, eventID: i32, data: crate::System::IntPtr);
            virtual(27) fn MarkLateLatchMatrixShaderPropertyID(matrixPropertyType: crate::UnityEngine::Rendering::CameraLateLatchMatrixType, shaderPropertyID: i32);
            virtual(57) fn SetGlobalBuffer_Il2CppString_ComputeBuffer0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SetGlobalBuffer";
            virtual(59) fn SetGlobalBuffer_Il2CppString_GraphicsBuffer2(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "SetGlobalBuffer";
            virtual(58) fn SetGlobalBuffer_i32_ComputeBuffer1(nameID: i32, value: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SetGlobalBuffer";
            virtual(60) fn SetGlobalBuffer_i32_GraphicsBuffer3(nameID: i32, value: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "SetGlobalBuffer";
            virtual(42) fn SetGlobalColor_Il2CppString1(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Color) = "SetGlobalColor";
            virtual(8) fn SetGlobalColor_i32_0(nameID: i32, value: crate::UnityEngine::Color) = "SetGlobalColor";
            virtual(62) fn SetGlobalConstantBuffer_ComputeBuffer_Il2CppString1(buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>, name: __il::Gc<__il::Il2CppString>, offset: i32, _cordl_size: i32) = "SetGlobalConstantBuffer";
            virtual(61) fn SetGlobalConstantBuffer_ComputeBuffer_i32_0(buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>, nameID: i32, offset: i32, _cordl_size: i32) = "SetGlobalConstantBuffer";
            virtual(64) fn SetGlobalConstantBuffer_GraphicsBuffer_Il2CppString3(buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, name: __il::Gc<__il::Il2CppString>, offset: i32, _cordl_size: i32) = "SetGlobalConstantBuffer";
            virtual(63) fn SetGlobalConstantBuffer_GraphicsBuffer_i32_2(buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, nameID: i32, offset: i32, _cordl_size: i32) = "SetGlobalConstantBuffer";
            virtual(22) fn SetGlobalDepthBias(bias: f32, slopeBias: f32);
            virtual(46) fn SetGlobalFloatArray_Il2CppString_Il2CppArray3(propertyName: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<f32>>) = "SetGlobalFloatArray";
            virtual(44) fn SetGlobalFloatArray_Il2CppString_List_1_1(propertyName: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::List_1<f32>>) = "SetGlobalFloatArray";
            virtual(23) fn SetGlobalFloatArray_i32_Il2CppArray0(nameID: i32, values: __il::Gc<__il::Il2CppArray<f32>>) = "SetGlobalFloatArray";
            virtual(45) fn SetGlobalFloatArray_i32_List_1_2(nameID: i32, values: __il::Gc<crate::System::Collections::Generic::List_1<f32>>) = "SetGlobalFloatArray";
            virtual(38) fn SetGlobalFloat_Il2CppString1(name: __il::Gc<__il::Il2CppString>, value: f32) = "SetGlobalFloat";
            virtual(4) fn SetGlobalFloat_i32_0(nameID: i32, value: f32) = "SetGlobalFloat";
            virtual(39) fn SetGlobalInt_Il2CppString1(name: __il::Gc<__il::Il2CppString>, value: i32) = "SetGlobalInt";
            virtual(5) fn SetGlobalInt_i32_0(nameID: i32, value: i32) = "SetGlobalInt";
            virtual(40) fn SetGlobalInteger_Il2CppString1(name: __il::Gc<__il::Il2CppString>, value: i32) = "SetGlobalInteger";
            virtual(6) fn SetGlobalInteger_i32_0(nameID: i32, value: i32) = "SetGlobalInteger";
            virtual(52) fn SetGlobalMatrixArray_Il2CppString_Il2CppArray3(propertyName: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>) = "SetGlobalMatrixArray";
            virtual(50) fn SetGlobalMatrixArray_Il2CppString_List_1_1(propertyName: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Matrix4x4>>) = "SetGlobalMatrixArray";
            virtual(25) fn SetGlobalMatrixArray_i32_Il2CppArray0(nameID: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>) = "SetGlobalMatrixArray";
            virtual(51) fn SetGlobalMatrixArray_i32_List_1_2(nameID: i32, values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Matrix4x4>>) = "SetGlobalMatrixArray";
            virtual(43) fn SetGlobalMatrix_Il2CppString1(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Matrix4x4) = "SetGlobalMatrix";
            virtual(9) fn SetGlobalMatrix_i32_0(nameID: i32, value: crate::UnityEngine::Matrix4x4) = "SetGlobalMatrix";
            virtual(53) fn SetGlobalTexture_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) = "SetGlobalTexture";
            virtual(55) fn SetGlobalTexture_Il2CppString_RenderTextureSubElement2(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, element: crate::UnityEngine::Rendering::RenderTextureSubElement) = "SetGlobalTexture";
            virtual(54) fn SetGlobalTexture_i32_1(nameID: i32, value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) = "SetGlobalTexture";
            virtual(56) fn SetGlobalTexture_i32_RenderTextureSubElement3(nameID: i32, value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, element: crate::UnityEngine::Rendering::RenderTextureSubElement) = "SetGlobalTexture";
            virtual(49) fn SetGlobalVectorArray_Il2CppString_Il2CppArray3(propertyName: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) = "SetGlobalVectorArray";
            virtual(47) fn SetGlobalVectorArray_Il2CppString_List_1_1(propertyName: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>) = "SetGlobalVectorArray";
            virtual(24) fn SetGlobalVectorArray_i32_Il2CppArray0(nameID: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) = "SetGlobalVectorArray";
            virtual(48) fn SetGlobalVectorArray_i32_List_1_2(nameID: i32, values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>) = "SetGlobalVectorArray";
            virtual(41) fn SetGlobalVector_Il2CppString1(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Vector4) = "SetGlobalVector";
            virtual(7) fn SetGlobalVector_i32_0(nameID: i32, value: crate::UnityEngine::Vector4) = "SetGlobalVector";
            virtual(0) fn SetInvertCulling(invertCulling: bool);
            virtual(18) fn SetKeyword_ByRef__cordl_bool0(keyword: __il::ByRef<crate::UnityEngine::Rendering::GlobalKeyword>, value: bool) = "SetKeyword";
            virtual(20) fn SetKeyword_ComputeShader_ByRef__cordl_bool2(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>, value: bool) = "SetKeyword";
            virtual(19) fn SetKeyword_Material_ByRef__cordl_bool1(material: __il::Gc<crate::UnityEngine::Material>, keyword: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>, value: bool) = "SetKeyword";
            virtual(26) fn SetLateLatchProjectionMatrices(projectionMat: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>);
            virtual(65) fn SetShadowSamplingMode(shadowmap: crate::UnityEngine::Rendering::RenderTargetIdentifier, mode: crate::UnityEngine::Rendering::ShadowSamplingMode);
            virtual(66) fn SetSinglePassStereo(mode: crate::UnityEngine::Rendering::SinglePassStereoMode);
            virtual(21) fn SetViewProjectionMatrices(view: crate::UnityEngine::Matrix4x4, proj: crate::UnityEngine::Matrix4x4);
            virtual(1) fn SetViewport(pixelRect: crate::UnityEngine::Rect);
            virtual(36) fn SetupCameraProperties(camera: __il::Gc<crate::UnityEngine::Camera>);
            virtual(28) fn UnmarkLateLatchMatrix(matrixPropertyType: crate::UnityEngine::Rendering::CameraLateLatchMatrixType);
        }
    }
}
