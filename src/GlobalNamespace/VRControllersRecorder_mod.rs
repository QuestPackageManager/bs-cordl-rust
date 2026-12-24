use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRControllersRecorder")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder", feature = "VRControllersRecorder")]
    class VRControllersRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _dontMoveHead: bool,
            pub _changeToNonVRCamera: bool,
            pub _adjustSabersPositionBasedOnHeadPosition: bool,
            pub _headRotationOffset: crate::UnityEngine::Vector3,
            pub _headPositionOffset: crate::UnityEngine::Vector3,
            pub _headSmooth: f32,
            pub _cameraFOV: f32,
            pub _controllersTimeOffset: f32,
            pub _controllersSmooth: f32,
            pub _controller0: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _controller1: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _headTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _recorderCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _spawnRotationTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _originTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _playerVRControllersManager: __il::Gc<crate::GlobalNamespace::PlayerVRControllersManager>,
            pub _smoothCameraController: __il::Gc<crate::GlobalNamespace::SmoothCameraController>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _recordingRelativePath: __il::Gc<__il::Il2CppString>,
            pub _mode: crate::GlobalNamespace::VRControllersRecorder_Mode,
            pub _controller0Transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _controller1Transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hasHead: bool,
            pub _hasController0: bool,
            pub _hasController1: bool,
            pub _state: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State>,
            pub _keyframeIndex: i32,
            pub _hasStarted: bool,
        }
        consts {
            kHeaderChar: __il::Il2CppChar = __il::Il2CppChar('v' as u16);
            kRecorderVersion: u32 = 1u32;
            kSavedDataRecorderVersion: u32 = 0u32;
            kSavedDataWithOffsetRecorderVersion: u32 = 1u32;
        }
        types {
            #[cfg(feature = "VRControllersRecorder+InitData")]
            pub InitData = crate::GlobalNamespace::VRControllersRecorder_InitData;
            #[cfg(feature = "VRControllersRecorder+Keyframe")]
            pub Keyframe = crate::GlobalNamespace::VRControllersRecorder_Keyframe;
            #[cfg(feature = "VRControllersRecorder+Mode")]
            pub Mode = crate::GlobalNamespace::VRControllersRecorder_Mode;
            #[cfg(feature = "VRControllersRecorder+SavedData")]
            pub SavedData = crate::GlobalNamespace::VRControllersRecorder_SavedData;
            #[cfg(feature = "VRControllersRecorder+State")]
            pub State = crate::GlobalNamespace::VRControllersRecorder_State;
            #[cfg(feature = "VRControllersRecorder+TypeSerializationBinder")]
            pub TypeSerializationBinder = crate::GlobalNamespace::VRControllersRecorder_TypeSerializationBinder;
        }
        methods {
            inst fn CheckNodes();
            static fn CreateAnimationClipFromRecording(recordingFilePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AnimationClip>;
            static fn GetBinaryFormatter() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryFormatter>;
            static fn GetSavedData(keyframes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData>;
            inst fn HandleControllerAnchorUpdate(controller: __il::Gc<crate::GlobalNamespace::VRController>, poseOffset: crate::UnityEngine::Pose);
            inst fn InjectDependencies(audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>, initData: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_InitData>);
            inst fn LateUpdate();
            inst fn Load() -> bool;
            static fn LoadSavedData(dataStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData>;
            static fn LoadStateWithDefaultOffset(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State>;
            static fn LoadState_Pose_Pose1(stream: __il::Gc<crate::System::IO::Stream>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State> = "LoadState";
            inst fn LoadState_Stream0(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State> = "LoadState";
            ctor fn New();
            inst fn OnDestroy();
            inst fn PlaybackTick();
            static fn ReadHeader(reader: __il::Gc<crate::System::IO::BinaryReader>) -> u32;
            inst fn RecordTick();
            inst fn Save();
            static fn SerializeSavedData(dataStream: __il::Gc<crate::System::IO::Stream>, savedData: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData>);
            inst fn SetBeatmapEditorPlaybackSettings(recordingData: crate::GlobalNamespace::BeatmapEditorStartTestLevelData_RecordingData);
            inst fn SetPositionAndRotation(transf: __il::Gc<crate::UnityEngine::Transform>, targetPos: crate::UnityEngine::Vector3, targetRot: crate::UnityEngine::Quaternion, t: f32);
            inst fn Start();
            inst fn Update();
            static fn WriteHeader(writer: __il::Gc<crate::System::IO::BinaryWriter>);
            static fn WriteTo(writer: __il::Gc<crate::System::IO::BinaryWriter>, state: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State>);
            inst fn _ctor() = ".ctor";
            inst fn get_changeToNonVRCamera() -> bool;
            inst fn get_currentPoses() -> crate::System::ValueTuple_3<crate::UnityEngine::Pose, crate::UnityEngine::Pose, crate::UnityEngine::Pose>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn set_changeToNonVRCamera(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+InitData")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/InitData", feature = "VRControllersRecorder+InitData")]
    class VRControllersRecorder_InitData: __il::Il2CppObject {
        fields {
            pub recordingRelativePath: __il::Gc<__il::Il2CppString>,
            pub mode: crate::GlobalNamespace::VRControllersRecorder_Mode,
        }
        methods {
            ctor fn New(recordingRelativePath: __il::Gc<__il::Il2CppString>, mode: crate::GlobalNamespace::VRControllersRecorder_Mode);
            inst fn _ctor(recordingRelativePath: __il::Gc<__il::Il2CppString>, mode: crate::GlobalNamespace::VRControllersRecorder_Mode) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+Keyframe")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/Keyframe", feature = "VRControllersRecorder+Keyframe")]
    class VRControllersRecorder_Keyframe: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConstructorStringGenerator,
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>,
        }
        fields {
            pub pos1: crate::UnityEngine::Vector3,
            pub pos2: crate::UnityEngine::Vector3,
            pub pos3: crate::UnityEngine::Vector3,
            pub rot1: crate::UnityEngine::Quaternion,
            pub rot2: crate::UnityEngine::Quaternion,
            pub rot3: crate::UnityEngine::Quaternion,
            pub _cordl_time: f32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VRControllersRecorder_Keyframe0(other: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>) -> bool = "Equals";
            static fn FromSerializable(ks: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData_KeyframeSerializable>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Pose_Pose_Pose_f32_0(leftController: crate::UnityEngine::Pose, rightController: crate::UnityEngine::Pose, head: crate::UnityEngine::Pose, _cordl_time: f32);
            ctor fn New_Vector3_Vector3_Vector3_Quaternion_Quaternion_Quaternion_f32_1(pos1: crate::UnityEngine::Vector3, pos2: crate::UnityEngine::Vector3, pos3: crate::UnityEngine::Vector3, rot1: crate::UnityEngine::Quaternion, rot2: crate::UnityEngine::Quaternion, rot3: crate::UnityEngine::Quaternion, _cordl_time: f32);
            static fn ReadFrom(reader: __il::Gc<crate::System::IO::BinaryReader>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>;
            inst fn ToConstructorString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToSerializable() -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData_KeyframeSerializable>;
            inst fn WriteTo(writer: __il::Gc<crate::System::IO::BinaryWriter>);
            inst fn _ctor_Pose_Pose_Pose_f32_0(leftController: crate::UnityEngine::Pose, rightController: crate::UnityEngine::Pose, head: crate::UnityEngine::Pose, _cordl_time: f32) = ".ctor";
            inst fn _ctor_Vector3_Vector3_Vector3_Quaternion_Quaternion_Quaternion_f32_1(pos1: crate::UnityEngine::Vector3, pos2: crate::UnityEngine::Vector3, pos3: crate::UnityEngine::Vector3, rot1: crate::UnityEngine::Quaternion, rot2: crate::UnityEngine::Quaternion, rot3: crate::UnityEngine::Quaternion, _cordl_time: f32) = ".ctor";
            inst fn get_headPose() -> crate::UnityEngine::Pose;
            inst fn get_leftControllerPose() -> crate::UnityEngine::Pose;
            inst fn get_rightControllerPose() -> crate::UnityEngine::Pose;
        }
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+Mode")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/Mode")]
    enum VRControllersRecorder_Mode: i32 {
        Off = 2i32,
        Playback = 1i32,
        Record = 0i32,
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+SavedData")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/SavedData", feature = "VRControllersRecorder+SavedData")]
    class VRControllersRecorder_SavedData: __il::Il2CppObject {
        fields {
            pub _keyframes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData_KeyframeSerializable>>>,
        }
        types {
            #[cfg(feature = "VRControllersRecorder+SavedData+KeyframeSerializable")]
            pub KeyframeSerializable = crate::GlobalNamespace::VRControllersRecorder_SavedData_KeyframeSerializable;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+SavedData+KeyframeSerializable")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/SavedData/KeyframeSerializable", feature = "VRControllersRecorder+SavedData+KeyframeSerializable")]
    class VRControllersRecorder_SavedData_KeyframeSerializable: __il::Il2CppObject {
        fields {
            pub _xPos1: f32,
            pub _yPos1: f32,
            pub _zPos1: f32,
            pub _xPos2: f32,
            pub _yPos2: f32,
            pub _zPos2: f32,
            pub _xPos3: f32,
            pub _yPos3: f32,
            pub _zPos3: f32,
            pub _xRot1: f32,
            pub _yRot1: f32,
            pub _zRot1: f32,
            pub _wRot1: f32,
            pub _xRot2: f32,
            pub _yRot2: f32,
            pub _zRot2: f32,
            pub _wRot2: f32,
            pub _xRot3: f32,
            pub _yRot3: f32,
            pub _zRot3: f32,
            pub _wRot3: f32,
            pub _time: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+State")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/State", feature = "VRControllersRecorder+State")]
    class VRControllersRecorder_State: __il::Il2CppObject {
        fields {
            pub _keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>,
            pub leftControllerOffset: crate::UnityEngine::Pose,
            pub rightControllerOffset: crate::UnityEngine::Pose,
            pub _version: u32,
        }
        methods {
            inst fn AddKeyframe(keyframe: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>);
            static fn FromSavedData(data: __il::Gc<crate::GlobalNamespace::VRControllersRecorder_SavedData>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State>;
            ctor fn New_3();
            ctor fn New_IEnumerable_1_Pose_Pose0(keyframes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose);
            ctor fn New_List_1_Pose_Pose1(keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose);
            ctor fn New_List_1_Pose_Pose_u32_2(keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose, version: u32);
            static fn ReadFrom(reader: __il::Gc<crate::System::IO::BinaryReader>) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State>;
            inst fn Upgrade(newLeftControllerOffset: crate::UnityEngine::Pose, newRightControllerOffset: crate::UnityEngine::Pose) -> __il::Gc<crate::GlobalNamespace::VRControllersRecorder_State>;
            inst fn WriteTo(writer: __il::Gc<crate::System::IO::BinaryWriter>);
            inst fn _ctor_3() = ".ctor";
            inst fn _ctor_IEnumerable_1_Pose_Pose0(keyframes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose) = ".ctor";
            inst fn _ctor_List_1_Pose_Pose1(keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose) = ".ctor";
            inst fn _ctor_List_1_Pose_Pose_u32_2(keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>, leftControllerOffset: crate::UnityEngine::Pose, rightControllerOffset: crate::UnityEngine::Pose, version: u32) = ".ctor";
            inst fn get_keyframes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::VRControllersRecorder_Keyframe>>>;
            inst fn get_version() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_VRControllersRecorder+TypeSerializationBinder")]
cordl_type! {
    #[il2cpp("", "VRControllersRecorder/TypeSerializationBinder", feature = "VRControllersRecorder+TypeSerializationBinder")]
    class VRControllersRecorder_TypeSerializationBinder: crate::System::Runtime::Serialization::SerializationBinder {
        methods {
            virtual(5) fn BindToType(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
