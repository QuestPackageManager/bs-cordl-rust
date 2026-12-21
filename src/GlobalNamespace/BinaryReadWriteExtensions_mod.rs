use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BinaryReadWriteExtensions")]
cordl_type! {
    #[il2cpp("", "BinaryReadWriteExtensions", feature = "BinaryReadWriteExtensions")]
    class BinaryReadWriteExtensions: __il::Il2CppObject {
        methods {
            static fn ReadColor(binaryReader: __il::Gc<crate::System::IO::BinaryReader>) -> crate::UnityEngine::Color;
            static fn ReadListOf<T>(binaryReader: __il::Gc<crate::System::IO::BinaryReader>, elementReader: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IO::BinaryReader>, T>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            static fn ReadPose(binaryReader: __il::Gc<crate::System::IO::BinaryReader>) -> crate::UnityEngine::Pose;
            static fn ReadQuaternion(binaryReader: __il::Gc<crate::System::IO::BinaryReader>) -> crate::UnityEngine::Quaternion;
            static fn ReadVector3(binaryReader: __il::Gc<crate::System::IO::BinaryReader>) -> crate::UnityEngine::Vector3;
            static fn WriteListOf<T>(binaryWriter: __il::Gc<crate::System::IO::BinaryWriter>, list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>, elementWriter: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::IO::BinaryWriter>, T>>);
            static fn Write_Color0(binaryWriter: __il::Gc<crate::System::IO::BinaryWriter>, color: crate::UnityEngine::Color) = "Write";
            static fn Write_Pose3(binaryWriter: __il::Gc<crate::System::IO::BinaryWriter>, pose: crate::UnityEngine::Pose) = "Write";
            static fn Write_Quaternion2(binaryWriter: __il::Gc<crate::System::IO::BinaryWriter>, quaternion: crate::UnityEngine::Quaternion) = "Write";
            static fn Write_Vector3_1(binaryWriter: __il::Gc<crate::System::IO::BinaryWriter>, vector: crate::UnityEngine::Vector3) = "Write";
        }
    }
}
