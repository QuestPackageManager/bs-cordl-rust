use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MaterialPropertyBlock")]
cordl_type! {
    #[il2cpp("UnityEngine", "MaterialPropertyBlock", feature = "UnityEngine+MaterialPropertyBlock")]
    class MaterialPropertyBlock: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+MaterialPropertyBlock+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::MaterialPropertyBlock_BindingsMarshaller;
        }
        methods {
            inst fn Clear_1() = "Clear";
            static fn Clear_Injected(_unity_self: crate::System::IntPtr, keepMemory: bool);
            inst fn Clear__cordl_bool0(keepMemory: bool) = "Clear";
            static fn CreateImpl() -> crate::System::IntPtr;
            static fn DestroyImpl(mpb: crate::System::IntPtr);
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn GetColor(nameID: i32) -> crate::UnityEngine::Color;
            inst fn GetColorImpl(name: i32) -> crate::UnityEngine::Color;
            static fn GetColorImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn GetFloat(nameID: i32) -> f32;
            inst fn GetFloatImpl(name: i32) -> f32;
            static fn GetFloatImpl_Injected(_unity_self: crate::System::IntPtr, name: i32) -> f32;
            inst fn GetMatrix(nameID: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetMatrixImpl(name: i32) -> crate::UnityEngine::Matrix4x4;
            static fn GetMatrixImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn GetVector(nameID: i32) -> crate::UnityEngine::Vector4;
            inst fn GetVectorImpl(name: i32) -> crate::UnityEngine::Vector4;
            static fn GetVectorImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, ret: __il::ByRefMut<crate::UnityEngine::Vector4>);
            ctor fn New();
            inst fn SetBufferImpl(name: i32, value: __il::Gc<crate::UnityEngine::ComputeBuffer>);
            static fn SetBufferImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: crate::System::IntPtr);
            inst fn SetBuffer_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SetBuffer";
            inst fn SetBuffer_i32_1(nameID: i32, value: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SetBuffer";
            inst fn SetColorImpl(name: i32, value: crate::UnityEngine::Color);
            static fn SetColorImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: __il::ByRef<crate::UnityEngine::Color>);
            inst fn SetColor_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Color) = "SetColor";
            inst fn SetColor_i32_1(nameID: i32, value: crate::UnityEngine::Color) = "SetColor";
            inst fn SetConstantBuffer(nameID: i32, value: __il::Gc<crate::UnityEngine::ComputeBuffer>, offset: i32, _cordl_size: i32);
            inst fn SetConstantBufferImpl(name: i32, value: __il::Gc<crate::UnityEngine::ComputeBuffer>, offset: i32, _cordl_size: i32);
            static fn SetConstantBufferImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: crate::System::IntPtr, offset: i32, _cordl_size: i32);
            inst fn SetFloatArrayImpl(name: i32, values: __il::Gc<__il::Il2CppArray<f32>>, count: i32);
            static fn SetFloatArrayImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, values: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, count: i32);
            inst fn SetFloatArray_Il2CppString_Il2CppArray2(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<f32>>) = "SetFloatArray";
            inst fn SetFloatArray_i32_Il2CppArray3(nameID: i32, values: __il::Gc<__il::Il2CppArray<f32>>) = "SetFloatArray";
            inst fn SetFloatArray_i32_Il2CppArray_i32_0(name: i32, values: __il::Gc<__il::Il2CppArray<f32>>, count: i32) = "SetFloatArray";
            inst fn SetFloatArray_i32_List_1_1(nameID: i32, values: __il::Gc<crate::System::Collections::Generic::List_1<f32>>) = "SetFloatArray";
            inst fn SetFloatImpl(name: i32, value: f32);
            static fn SetFloatImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: f32);
            inst fn SetFloat_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: f32) = "SetFloat";
            inst fn SetFloat_i32_1(nameID: i32, value: f32) = "SetFloat";
            inst fn SetIntImpl(name: i32, value: i32);
            static fn SetIntImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: i32);
            inst fn SetInt_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: i32) = "SetInt";
            inst fn SetInt_i32_1(nameID: i32, value: i32) = "SetInt";
            inst fn SetInteger(nameID: i32, value: i32);
            inst fn SetMatrixArrayImpl(name: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>, count: i32);
            static fn SetMatrixArrayImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, values: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, count: i32);
            inst fn SetMatrixArray_Il2CppString1(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>) = "SetMatrixArray";
            inst fn SetMatrixArray_i32_2(nameID: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>) = "SetMatrixArray";
            inst fn SetMatrixArray_i32_i32_0(name: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>, count: i32) = "SetMatrixArray";
            inst fn SetMatrixImpl(name: i32, value: crate::UnityEngine::Matrix4x4);
            static fn SetMatrixImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: __il::ByRef<crate::UnityEngine::Matrix4x4>);
            inst fn SetMatrix_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Matrix4x4) = "SetMatrix";
            inst fn SetMatrix_i32_1(nameID: i32, value: crate::UnityEngine::Matrix4x4) = "SetMatrix";
            inst fn SetRenderTextureImpl(name: i32, value: __il::Gc<crate::UnityEngine::RenderTexture>, element: crate::UnityEngine::Rendering::RenderTextureSubElement);
            static fn SetRenderTextureImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: crate::System::IntPtr, element: crate::UnityEngine::Rendering::RenderTextureSubElement);
            inst fn SetTextureImpl(name: i32, value: __il::Gc<crate::UnityEngine::Texture>);
            static fn SetTextureImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: crate::System::IntPtr);
            inst fn SetTexture_Il2CppString_Texture0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::UnityEngine::Texture>) = "SetTexture";
            inst fn SetTexture_i32_RenderTexture_RenderTextureSubElement2(nameID: i32, value: __il::Gc<crate::UnityEngine::RenderTexture>, element: crate::UnityEngine::Rendering::RenderTextureSubElement) = "SetTexture";
            inst fn SetTexture_i32_Texture1(nameID: i32, value: __il::Gc<crate::UnityEngine::Texture>) = "SetTexture";
            inst fn SetVectorArrayImpl(name: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, count: i32);
            static fn SetVectorArrayImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, values: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, count: i32);
            inst fn SetVectorArray_Il2CppString1(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) = "SetVectorArray";
            inst fn SetVectorArray_i32_2(nameID: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) = "SetVectorArray";
            inst fn SetVectorArray_i32_i32_0(name: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, count: i32) = "SetVectorArray";
            inst fn SetVectorImpl(name: i32, value: crate::UnityEngine::Vector4);
            static fn SetVectorImpl_Injected(_unity_self: crate::System::IntPtr, name: i32, value: __il::ByRef<crate::UnityEngine::Vector4>);
            inst fn SetVector_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Vector4) = "SetVector";
            inst fn SetVector_i32_1(nameID: i32, value: crate::UnityEngine::Vector4) = "SetVector";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+MaterialPropertyBlock+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "MaterialPropertyBlock/BindingsMarshaller", feature = "UnityEngine+MaterialPropertyBlock+BindingsMarshaller")]
    class MaterialPropertyBlock_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>) -> crate::System::IntPtr;
        }
    }
}
