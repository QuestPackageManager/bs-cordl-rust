use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GraphicsBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "GraphicsBuffer", feature = "UnityEngine+GraphicsBuffer")]
    class GraphicsBuffer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+GraphicsBuffer+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::GraphicsBuffer_BindingsMarshaller;
            #[cfg(feature = "UnityEngine+GraphicsBuffer+IndirectDrawIndexedArgs")]
            pub IndirectDrawIndexedArgs = crate::UnityEngine::GraphicsBuffer_IndirectDrawIndexedArgs;
            #[cfg(feature = "UnityEngine+GraphicsBuffer+Target")]
            pub TargetType = crate::UnityEngine::GraphicsBuffer_Target;
            #[cfg(feature = "UnityEngine+GraphicsBuffer+UsageFlags")]
            pub UsageFlags = crate::UnityEngine::GraphicsBuffer_UsageFlags;
        }
        methods {
            inst fn BeginBufferWrite(offset: i32, _cordl_size: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn BeginBufferWrite_Injected(_unity_self: crate::System::IntPtr, offset: i32, _cordl_size: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn DestroyBuffer(buf: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            static fn DestroyBuffer_Injected(buf: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EndBufferWrite(bytesWritten: i32);
            static fn EndBufferWrite_Injected(_unity_self: crate::System::IntPtr, bytesWritten: i32);
            virtual(1) fn Finalize();
            inst fn GetData(data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32);
            inst fn GetUsageFlags() -> crate::UnityEngine::GraphicsBuffer_UsageFlags;
            static fn GetUsageFlags_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::GraphicsBuffer_UsageFlags;
            static fn InitBuffer(target: crate::UnityEngine::GraphicsBuffer_Target, usageFlags: crate::UnityEngine::GraphicsBuffer_UsageFlags, count: i32, stride: i32) -> crate::System::IntPtr;
            inst fn InternalGetData(data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32, elemSize: i32);
            static fn InternalGetData_Injected(_unity_self: crate::System::IntPtr, data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32, elemSize: i32);
            inst fn InternalInitialization(target: crate::UnityEngine::GraphicsBuffer_Target, usageFlags: crate::UnityEngine::GraphicsBuffer_UsageFlags, count: i32, stride: i32);
            inst fn InternalSetData(data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, graphicsBufferStartIndex: i32, count: i32, elemSize: i32);
            static fn InternalSetData_Injected(_unity_self: crate::System::IntPtr, data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, graphicsBufferStartIndex: i32, count: i32, elemSize: i32);
            inst fn InternalSetNativeData(data: crate::System::IntPtr, nativeBufferStartIndex: i32, graphicsBufferStartIndex: i32, count: i32, elemSize: i32);
            static fn InternalSetNativeData_Injected(_unity_self: crate::System::IntPtr, data: crate::System::IntPtr, nativeBufferStartIndex: i32, graphicsBufferStartIndex: i32, count: i32, elemSize: i32);
            inst fn IsValid() -> bool;
            static fn IsValidBuffer(buf: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> bool;
            static fn IsValidBuffer_Injected(buf: crate::System::IntPtr) -> bool;
            static fn IsVertexIndexOrCopyOnly(target: crate::UnityEngine::GraphicsBuffer_Target) -> bool;
            inst fn LockBufferForWrite<T>(bufferStartIndex: i32, count: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            ctor fn New_GraphicsBuffer_Target_GraphicsBuffer_UsageFlags_i32_i32_2(target: crate::UnityEngine::GraphicsBuffer_Target, usageFlags: crate::UnityEngine::GraphicsBuffer_UsageFlags, count: i32, stride: i32);
            ctor fn New_GraphicsBuffer_Target_i32_i32_1(target: crate::UnityEngine::GraphicsBuffer_Target, count: i32, stride: i32);
            ctor fn New_IntPtr0(ptr: crate::System::IntPtr);
            inst fn Release();
            static fn RequiresCompute(target: crate::UnityEngine::GraphicsBuffer_Target) -> bool;
            inst fn SetData_Array0(data: __il::Gc<crate::System::Array>) = "SetData";
            inst fn SetData_Array_i32_i32_i32_2(data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, graphicsBufferStartIndex: i32, count: i32) = "SetData";
            inst fn SetData_NativeArray_1_1<T>(data: crate::Unity::Collections::NativeArray_1<T>) = "SetData";
            inst fn SetData_NativeArray_1_i32_i32_i32_3<T>(data: crate::Unity::Collections::NativeArray_1<T>, nativeBufferStartIndex: i32, graphicsBufferStartIndex: i32, count: i32) = "SetData";
            inst fn SetName(name: __il::Gc<__il::Il2CppString>);
            static fn SetName_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn UnlockBufferAfterWrite<T>(countWritten: i32);
            inst fn _ctor_GraphicsBuffer_Target_GraphicsBuffer_UsageFlags_i32_i32_2(target: crate::UnityEngine::GraphicsBuffer_Target, usageFlags: crate::UnityEngine::GraphicsBuffer_UsageFlags, count: i32, stride: i32) = ".ctor";
            inst fn _ctor_GraphicsBuffer_Target_i32_i32_1(target: crate::UnityEngine::GraphicsBuffer_Target, count: i32, stride: i32) = ".ctor";
            inst fn _ctor_IntPtr0(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_bufferHandle() -> crate::UnityEngine::GraphicsBufferHandle;
            static fn get_bufferHandle_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::GraphicsBufferHandle>);
            inst fn get_count() -> i32;
            static fn get_count_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_stride() -> i32;
            static fn get_stride_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_usageFlags() -> crate::UnityEngine::GraphicsBuffer_UsageFlags;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GraphicsBuffer+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "GraphicsBuffer/BindingsMarshaller", feature = "UnityEngine+GraphicsBuffer+BindingsMarshaller")]
    class GraphicsBuffer_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            static fn ConvertToNative(graphicsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GraphicsBuffer+IndirectDrawIndexedArgs")]
cordl_type! {
    #[il2cpp("UnityEngine", "GraphicsBuffer/IndirectDrawIndexedArgs", feature = "UnityEngine+GraphicsBuffer+IndirectDrawIndexedArgs")]
    struct GraphicsBuffer_IndirectDrawIndexedArgs {
        fields {
            pub _indexCountPerInstance_k__BackingField: u32,
            pub _instanceCount_k__BackingField: u32,
            pub _startIndex_k__BackingField: u32,
            pub _baseVertexIndex_k__BackingField: u32,
            pub _startInstance_k__BackingField: u32,
        }
        methods {
            inst fn set_indexCountPerInstance(value: u32);
            inst fn set_instanceCount(value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GraphicsBuffer+Target")]
cordl_type! {
    #[il2cpp("UnityEngine", "GraphicsBuffer/Target")]
    enum GraphicsBuffer_Target: i32 {
        Append = 64i32,
        Constant = 512i32,
        CopyDestination = 8i32,
        CopySource = 4i32,
        Counter = 128i32,
        Index = 2i32,
        IndirectArguments = 256i32,
        Raw = 32i32,
        Structured = 16i32,
        Vertex = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GraphicsBuffer+UsageFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "GraphicsBuffer/UsageFlags")]
    enum GraphicsBuffer_UsageFlags: i32 {
        LockBufferForWrite = 1i32,
        None = 0i32,
    }
}
