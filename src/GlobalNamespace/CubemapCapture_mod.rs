use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CubemapCapture")]
cordl_type! {
    #[il2cpp("", "CubemapCapture", feature = "CubemapCapture")]
    class CubemapCapture: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _triggerKey: crate::UnityEngine::InputSystem::Key,
            pub _cubemapSize: i32,
            pub _saveDirectoryAbsolutePath: __il::Gc<__il::Il2CppString>,
            pub _imageType: crate::GlobalNamespace::CubemapCapture_ImageType,
            pub _jpegCompression: i32,
            pub _exrFlags: crate::UnityEngine::Texture2D_EXRFlags,
            pub _faces: __il::Gc<__il::Il2CppArray<crate::UnityEngine::CubemapFace>>,
            pub _faceAngles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        types {
            #[cfg(feature = "CubemapCapture+ImageType")]
            pub ImageType = crate::GlobalNamespace::CubemapCapture_ImageType;
        }
        methods {
            inst fn GenerateAndSaveCubemapTexture();
            ctor fn New();
            inst fn RenderCubemapTexture(cubemap: __il::Gc<crate::UnityEngine::Cubemap>);
            inst fn SaveCubemapTexture(cubemap: __il::Gc<crate::UnityEngine::Cubemap>, path: __il::Gc<__il::Il2CppString>);
            inst fn SerializeTextureToByteArray(texture: __il::Gc<crate::UnityEngine::Texture2D>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CubemapCapture+ImageType")]
cordl_type! {
    #[il2cpp("", "CubemapCapture/ImageType")]
    enum CubemapCapture_ImageType: i32 {
        EXR = 3i32,
        JPEG = 1i32,
        PNG = 0i32,
        TGA = 2i32,
    }
}
