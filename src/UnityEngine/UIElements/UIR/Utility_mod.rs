use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Utility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Utility", feature = "UnityEngine+UIElements+UIR+Utility")]
    class Utility: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+Utility+GPUBufferType")]
            pub GPUBufferType = crate::UnityEngine::UIElements::UIR::Utility_GPUBufferType;
            #[cfg(feature = "UnityEngine+UIElements+UIR+Utility+GPUBuffer_1")]
            pub GPUBuffer_1<T> = crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<T>;
        }
        methods {
            static fn AllocateBuffer(elementCount: i32, elementStride: i32, vertexBuffer: bool) -> crate::System::IntPtr;
            static fn AllocateShaderPropertySheet() -> crate::System::IntPtr;
            static fn ApplyShaderPropertySheet(shaderPropertySheet: crate::System::IntPtr);
            static fn CPUFencePassed(fence: u32) -> bool;
            static fn CreateStencilState(stencilState: crate::UnityEngine::Rendering::StencilState) -> crate::System::IntPtr;
            static fn CreateStencilState_Injected(stencilState: __il::ByRef<crate::UnityEngine::Rendering::StencilState>) -> crate::System::IntPtr;
            static fn DisableScissor();
            static fn DrawRanges(ib: crate::System::IntPtr, vertexStreams: __il::Gc<__il::Il2CppObject>, streamCount: i32, ranges: crate::System::IntPtr, rangeCount: i32, vertexDecl: crate::System::IntPtr);
            static fn FreeBuffer(buffer: crate::System::IntPtr);
            static fn GetActiveViewport() -> crate::UnityEngine::RectInt;
            static fn GetActiveViewport_Injected(ret: __il::ByRefMut<crate::UnityEngine::RectInt>);
            static fn GetUnityProjectionMatrix() -> crate::UnityEngine::Matrix4x4;
            static fn GetUnityProjectionMatrix_Injected(ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn GetVertexDeclaration(vertexAttributes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::VertexAttributeDescriptor>>) -> crate::System::IntPtr;
            static fn GetVertexDeclaration_Injected(vertexAttributes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn HasMappedBufferRange() -> bool;
            static fn InsertCPUFence() -> u32;
            static fn NotifyOfUIREvents(subscribe: bool);
            static fn ProfileDrawChainBegin();
            static fn ProfileDrawChainEnd();
            static fn RaiseEngineUpdate();
            static fn RaiseFlushPendingResources();
            static fn RaiseGraphicsResourcesRecreate(recreate: bool);
            static fn ReleasePropertySheet(shaderPropertySheet: crate::System::IntPtr);
            static fn SetAllTextures(shaderPropertySheet: crate::System::IntPtr, textureNames: crate::System::IntPtr, texturePtrs: crate::System::IntPtr, count: i32);
            static fn SetPropertyBlock(props: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            static fn SetPropertyBlock_Injected(props: crate::System::IntPtr);
            static fn SetScissorRect(scissorRect: crate::UnityEngine::RectInt);
            static fn SetScissorRect_Injected(scissorRect: __il::ByRef<crate::UnityEngine::RectInt>);
            static fn SetStencilState(stencilState: crate::System::IntPtr, stencilRef: i32);
            static fn SetVectorArray_Injected(shaderPropertySheet: crate::System::IntPtr, name: i32, values: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, count: i32);
            static fn SetVectorArray_IntPtr_i32_Il2CppArray0(shaderPropertySheet: crate::System::IntPtr, nameID: i32, vector4s: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) = "SetVectorArray";
            static fn SetVectorArray_i32_1(shaderPropertySheet: crate::System::IntPtr, name: i32, values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, count: i32) = "SetVectorArray";
            static fn SyncRenderThread();
            static fn UpdateBufferRanges(buffer: crate::System::IntPtr, ranges: crate::System::IntPtr, rangeCount: i32, writeRangeStart: i32, writeRangeEnd: i32);
            static fn WaitForCPUFencePassed(fence: u32);
            static fn add_EngineUpdate(value: __il::Gc<crate::System::Action>);
            static fn add_FlushPendingResources(value: __il::Gc<crate::System::Action>);
            static fn add_GraphicsResourcesRecreate(value: __il::Gc<crate::System::Action_1<bool>>);
            static fn remove_EngineUpdate(value: __il::Gc<crate::System::Action>);
            static fn remove_FlushPendingResources(value: __il::Gc<crate::System::Action>);
            static fn remove_GraphicsResourcesRecreate(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Utility+GPUBufferType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Utility/GPUBufferType")]
    enum Utility_GPUBufferType: i32 {
        Index = 1i32,
        Vertex = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Utility+GPUBuffer_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Utility/GPUBuffer`1", feature = "UnityEngine+UIElements+UIR+Utility+GPUBuffer_1")]
    class Utility_GPUBuffer_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub buffer: crate::System::IntPtr,
            pub elemCount: i32,
            pub elemStride: i32,
        }
        methods {
            inst fn Dispose();
            ctor fn New(elementCount: i32, _cordl_type: crate::UnityEngine::UIElements::UIR::Utility_GPUBufferType);
            inst fn UpdateRanges(ranges: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::UIR::GfxUpdateBufferRange>, rangesMin: i32, rangesMax: i32);
            inst fn _ctor(elementCount: i32, _cordl_type: crate::UnityEngine::UIElements::UIR::Utility_GPUBufferType) = ".ctor";
            inst fn get_BufferPointer() -> crate::System::IntPtr;
            inst fn get_ElementStride() -> i32;
        }
    }
}
