use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGLTFAccessor")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAccessor", feature = "OVRGLTFAccessor")]
    class OVRGLTFAccessor: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _accessors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRGLTFAccessor_GLTFAccessor>>,
            pub _bufferViews: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRGLTFAccessor_GLTFBufferView>>,
            pub _buffers: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRGLTFAccessor_GLTFBuffer>>,
            pub _binaryChunk: __il::Gc<crate::System::IO::Stream>,
            pub _binaryChunkLength: i32,
            pub _binaryChunkStart: i32,
            pub _reader: __il::Gc<crate::System::IO::BinaryReader>,
            pub _activeGltfAccessor: crate::GlobalNamespace::OVRGLTFAccessor_GLTFAccessor,
            pub _activeBufferView: crate::GlobalNamespace::OVRGLTFAccessor_GLTFBufferView,
            pub _activeBuffer: crate::GlobalNamespace::OVRGLTFAccessor_GLTFBuffer,
            pub _activeBufferOffset: i32,
            pub _requireStrideSeek: bool,
        }
        types {
            #[cfg(feature = "OVRGLTFAccessor+GLTFAccessor")]
            pub GLTFAccessor = crate::GlobalNamespace::OVRGLTFAccessor_GLTFAccessor;
            #[cfg(feature = "OVRGLTFAccessor+GLTFBuffer")]
            pub GLTFBuffer = crate::GlobalNamespace::OVRGLTFAccessor_GLTFBuffer;
            #[cfg(feature = "OVRGLTFAccessor+GLTFBufferView")]
            pub GLTFBufferView = crate::GlobalNamespace::OVRGLTFAccessor_GLTFBufferView;
        }
        methods {
            inst fn Dispose();
            inst fn GetDataCount() -> i32;
            inst fn GetMaxValueForType(_cordl_type: crate::GlobalNamespace::OVRGLTFComponentType) -> f32;
            inst fn GetStrideForType(_cordl_type: crate::GlobalNamespace::OVRGLTFComponentType) -> i32;
            ctor fn New(accessorsRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, bufferViewsRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, buffersRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, binaryChunkReader: __il::Gc<crate::System::IO::BinaryReader>, binaryChinkStart: i32, binaryChunkLength: i32);
            static fn ReadAsFloat(reader: __il::Gc<crate::System::IO::BinaryReader>, _cordl_type: crate::GlobalNamespace::OVRGLTFComponentType) -> f32;
            static fn ReadAsInt(reader: __il::Gc<crate::System::IO::BinaryReader>, _cordl_type: crate::GlobalNamespace::OVRGLTFComponentType) -> i32;
            inst fn ReadBuffer(bufferViewIndex: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ReadColor() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn ReadFloat() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn ReadInt() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn ReadJoints(resultsBoneWeights: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::BoneWeight>>>);
            inst fn ReadMatrix4x4(conversionScale: crate::UnityEngine::Vector3) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn ReadQuaterion(gltfToUnitySpaceRotation: crate::UnityEngine::Vector4) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Quaternion>>;
            inst fn ReadVector2() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            inst fn ReadVector3(conversionScale: crate::UnityEngine::Vector3) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn ReadVector4(conversionScale: crate::UnityEngine::Vector4) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>;
            inst fn ReadWeights(resultsBoneWeights: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::BoneWeight>>>);
            inst fn Seek(accessorIndex: i32, onlyBufferView: bool);
            inst fn SeekStride(strideIndex: i32);
            static fn ToOVRType(_cordl_type: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRGLTFType;
            static fn TryCreate(accessorsRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, bufferViewsRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, buffersRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, binaryChunk: __il::Gc<crate::System::IO::Stream>, dataAccessor: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::OVRGLTFAccessor>>) -> bool;
            inst fn _ctor(accessorsRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, bufferViewsRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, buffersRoot: __il::Gc<crate::OVRSimpleJSON::JSONNode>, binaryChunkReader: __il::Gc<crate::System::IO::BinaryReader>, binaryChinkStart: i32, binaryChunkLength: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAccessor+GLTFAccessor")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAccessor/GLTFAccessor", feature = "OVRGLTFAccessor+GLTFAccessor")]
    struct OVRGLTFAccessor_GLTFAccessor {
        fields {
            pub Type: crate::GlobalNamespace::OVRGLTFType,
            pub ComponentType: crate::GlobalNamespace::OVRGLTFComponentType,
            pub ComponentTypeStride: i32,
            pub BufferViewIndex: i32,
            pub ByteOffset: i32,
            pub Count: i32,
            pub Min: __il::Gc<crate::OVRSimpleJSON::JSONNode>,
            pub Max: __il::Gc<crate::OVRSimpleJSON::JSONNode>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAccessor+GLTFBuffer")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAccessor/GLTFBuffer", feature = "OVRGLTFAccessor+GLTFBuffer")]
    struct OVRGLTFAccessor_GLTFBuffer {
        fields {
            pub ByteLength: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAccessor+GLTFBufferView")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAccessor/GLTFBufferView", feature = "OVRGLTFAccessor+GLTFBufferView")]
    struct OVRGLTFAccessor_GLTFBufferView {
        fields {
            pub BufferIndex: i32,
            pub ByteOffset: i32,
            pub ByteLength: i32,
            pub ByteStride: i32,
        }
    }
}
