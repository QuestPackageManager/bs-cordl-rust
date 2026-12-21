use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ComputeBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "ComputeBuffer", feature = "UnityEngine+ComputeBuffer")]
    class ComputeBuffer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+ComputeBuffer+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::ComputeBuffer_BindingsMarshaller;
        }
        methods {
            static fn DestroyBuffer(buf: __il::Gc<crate::UnityEngine::ComputeBuffer>);
            static fn DestroyBuffer_Injected(buf: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            static fn InitBuffer(count: i32, stride: i32, _cordl_type: crate::UnityEngine::ComputeBufferType, usage: crate::UnityEngine::ComputeBufferMode) -> crate::System::IntPtr;
            inst fn InternalSetData(data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32, elemSize: i32);
            static fn InternalSetData_Injected(_unity_self: crate::System::IntPtr, data: __il::Gc<crate::System::Array>, managedBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32, elemSize: i32);
            inst fn InternalSetNativeData(data: crate::System::IntPtr, nativeBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32, elemSize: i32);
            static fn InternalSetNativeData_Injected(_unity_self: crate::System::IntPtr, data: crate::System::IntPtr, nativeBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32, elemSize: i32);
            inst fn IsValid() -> bool;
            static fn IsValidBuffer(buf: __il::Gc<crate::UnityEngine::ComputeBuffer>) -> bool;
            static fn IsValidBuffer_Injected(buf: crate::System::IntPtr) -> bool;
            ctor fn New_ComputeBufferType1(count: i32, stride: i32, _cordl_type: crate::UnityEngine::ComputeBufferType);
            ctor fn New_ComputeBufferType_ComputeBufferMode_i32_2(count: i32, stride: i32, _cordl_type: crate::UnityEngine::ComputeBufferType, usage: crate::UnityEngine::ComputeBufferMode, stackDepth: i32);
            ctor fn New_i32_i32_0(count: i32, stride: i32);
            inst fn Release();
            inst fn SetData_Array0(data: __il::Gc<crate::System::Array>) = "SetData";
            inst fn SetData_NativeArray_1_1<T>(data: crate::Unity::Collections::NativeArray_1<T>) = "SetData";
            inst fn SetData_NativeArray_1_i32_i32_i32_2<T>(data: crate::Unity::Collections::NativeArray_1<T>, nativeBufferStartIndex: i32, computeBufferStartIndex: i32, count: i32) = "SetData";
            inst fn _ctor_ComputeBufferType1(count: i32, stride: i32, _cordl_type: crate::UnityEngine::ComputeBufferType) = ".ctor";
            inst fn _ctor_ComputeBufferType_ComputeBufferMode_i32_2(count: i32, stride: i32, _cordl_type: crate::UnityEngine::ComputeBufferType, usage: crate::UnityEngine::ComputeBufferMode, stackDepth: i32) = ".ctor";
            inst fn _ctor_i32_i32_0(count: i32, stride: i32) = ".ctor";
            inst fn get_count() -> i32;
            static fn get_count_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_stride() -> i32;
            static fn get_stride_Injected(_unity_self: crate::System::IntPtr) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ComputeBuffer+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "ComputeBuffer/BindingsMarshaller", feature = "UnityEngine+ComputeBuffer+BindingsMarshaller")]
    class ComputeBuffer_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(computeBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>) -> crate::System::IntPtr;
        }
    }
}
