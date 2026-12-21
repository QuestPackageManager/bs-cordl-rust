use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPassthroughColorLut")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut", feature = "OVRPassthroughColorLut")]
    class OVRPassthroughColorLut: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _Resolution_k__BackingField: u32,
            pub _Channels_k__BackingField: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels,
            pub _colorLutHandle: u64,
            pub _allocHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub _lutData: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData,
            pub _channelCount: i32,
            pub _colorBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub _locker: __il::Gc<__il::Il2CppObject>,
            pub _createState: crate::GlobalNamespace::OVRPassthroughColorLut_CreateState,
        }
        consts {
            RecomendedBatchSize: i32 = 128i32;
        }
        types {
            #[cfg(feature = "OVRPassthroughColorLut+ColorChannels")]
            pub ColorChannels = crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels;
            #[cfg(feature = "OVRPassthroughColorLut+ColorLutTextureConverter")]
            pub ColorLutTextureConverter = crate::GlobalNamespace::OVRPassthroughColorLut_ColorLutTextureConverter;
            #[cfg(feature = "OVRPassthroughColorLut+CreateState")]
            pub CreateState = crate::GlobalNamespace::OVRPassthroughColorLut_CreateState;
            #[cfg(feature = "OVRPassthroughColorLut+WriteColorsAsBytesJob")]
            pub WriteColorsAsBytesJob = crate::GlobalNamespace::OVRPassthroughColorLut_WriteColorsAsBytesJob;
        }
        methods {
            static fn ChannelsToCount(channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels) -> i32;
            inst fn Create(lutData: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData);
            inst fn CreateLutData(colorBytes: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>) -> crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData;
            inst fn CreateLutDataFromArray_Il2CppArray0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) -> crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData = "CreateLutDataFromArray";
            inst fn CreateLutDataFromArray_Il2CppArray1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>) -> crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData = "CreateLutDataFromArray";
            inst fn CreateLutDataFromArray_Il2CppArray2(colors: __il::Gc<__il::Il2CppArray<u8>>) -> crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData = "CreateLutDataFromArray";
            inst fn CreateLutDataFromTexture(lut: __il::Gc<crate::UnityEngine::Texture2D>, flipY: bool) -> crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData;
            inst fn Destroy();
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn FreeAllocHandle();
            static fn GetArraySize<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> i32;
            static fn GetChannelsForTextureFormat(format: crate::UnityEngine::TextureFormat) -> crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels;
            static fn GetResolutionFromSize(_cordl_size: i32) -> u32;
            static fn GetTextureSize(texture: __il::Gc<crate::UnityEngine::Texture2D>) -> i32;
            static fn GetTextureSizeFromByteArray(initialColorLut: __il::Gc<__il::Il2CppArray<u8>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels) -> i32;
            inst fn InternalCreate();
            static fn IsPowerOfTwo(x: u32) -> bool;
            static fn IsResolutionAccepted(resolution: u32, _cordl_size: i32, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn IsTextureSupported(texture: __il::Gc<crate::UnityEngine::Texture2D>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn IsValidLutUpdate<T>(colorArray: __il::Gc<__il::Il2CppArray<T>>, elementByteSize: i32) -> bool;
            inst fn IsValidUpdateResolution(lutSize: i32, elementByteSize: i32) -> bool;
            ctor fn New_Il2CppArray_OVRPassthroughColorLut_ColorChannels1(initialColorLut: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels);
            ctor fn New_Il2CppArray_OVRPassthroughColorLut_ColorChannels2(initialColorLut: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels);
            ctor fn New_Il2CppArray_OVRPassthroughColorLut_ColorChannels3(initialColorLut: __il::Gc<__il::Il2CppArray<u8>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels);
            ctor fn New_Texture2D__cordl_bool0(initialLutTexture: __il::Gc<crate::UnityEngine::Texture2D>, flipY: bool);
            ctor fn New_i32_OVRPassthroughColorLut_ColorChannels4(_cordl_size: i32, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels);
            inst fn Recreate();
            inst fn RefreshIfInitialized(isInitialized: bool);
            inst fn UpdateFrom_Il2CppArray0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) = "UpdateFrom";
            inst fn UpdateFrom_Il2CppArray1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>) = "UpdateFrom";
            inst fn UpdateFrom_Il2CppArray2(colors: __il::Gc<__il::Il2CppArray<u8>>) = "UpdateFrom";
            inst fn UpdateFrom_Texture2D__cordl_bool3(lutTexture: __il::Gc<crate::UnityEngine::Texture2D>, flipY: bool) = "UpdateFrom";
            inst fn WriteColorsAsBytes_Il2CppArray_Il2CppArray0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, target: __il::Gc<__il::Il2CppArray<u8>>) = "WriteColorsAsBytes";
            inst fn WriteColorsAsBytes_Il2CppArray_Il2CppArray1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, target: __il::Gc<__il::Il2CppArray<u8>>) = "WriteColorsAsBytes";
            inst fn _ctor_Il2CppArray_OVRPassthroughColorLut_ColorChannels1(initialColorLut: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels) = ".ctor";
            inst fn _ctor_Il2CppArray_OVRPassthroughColorLut_ColorChannels2(initialColorLut: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels) = ".ctor";
            inst fn _ctor_Il2CppArray_OVRPassthroughColorLut_ColorChannels3(initialColorLut: __il::Gc<__il::Il2CppArray<u8>>, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels) = ".ctor";
            inst fn _ctor_Texture2D__cordl_bool0(initialLutTexture: __il::Gc<crate::UnityEngine::Texture2D>, flipY: bool) = ".ctor";
            inst fn _ctor_i32_OVRPassthroughColorLut_ColorChannels4(_cordl_size: i32, channels: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels) = ".ctor";
            inst fn get_Channels() -> crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels;
            inst fn get_IsInitialized() -> bool;
            inst fn get_IsValid() -> bool;
            inst fn get_Resolution() -> u32;
            inst fn set_Channels(value: crate::GlobalNamespace::OVRPassthroughColorLut_ColorChannels);
            inst fn set_Resolution(value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughColorLut+ColorChannels")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut/ColorChannels")]
    enum OVRPassthroughColorLut_ColorChannels: i32 {
        Rgb = 1i32,
        Rgba = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughColorLut+ColorLutTextureConverter")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut/ColorLutTextureConverter", feature = "OVRPassthroughColorLut+ColorLutTextureConverter")]
    class OVRPassthroughColorLut_ColorLutTextureConverter: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRPassthroughColorLut+ColorLutTextureConverter+MapColorValuesJob")]
            pub MapColorValuesJob = crate::GlobalNamespace::OVRPassthroughColorLut_ColorLutTextureConverter_MapColorValuesJob;
            #[cfg(feature = "OVRPassthroughColorLut+ColorLutTextureConverter+TextureSettings")]
            pub TextureSettings = crate::GlobalNamespace::OVRPassthroughColorLut_ColorLutTextureConverter_TextureSettings;
        }
        methods {
            static fn GetTextureSettings(lut: __il::Gc<crate::UnityEngine::Texture2D>, channelCount: i32, flipY: bool) -> crate::GlobalNamespace::OVRPassthroughColorLut_ColorLutTextureConverter_TextureSettings;
            static fn MapColorValues(settings: crate::GlobalNamespace::OVRPassthroughColorLut_ColorLutTextureConverter_TextureSettings, source: crate::Unity::Collections::NativeArray_1<u8>, target: __il::Gc<__il::Il2CppArray<u8>>);
            static fn TextureToColorByteMap(lut: __il::Gc<crate::UnityEngine::Texture2D>, channelCount: i32, target: __il::Gc<__il::Il2CppArray<u8>>, flipY: bool);
            static fn TryGetTextureLayout(width: i32, height: i32, resolution: __il::ByRefMut<i32>, slicesPerRow: __il::ByRefMut<i32>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughColorLut+ColorLutTextureConverter+MapColorValuesJob")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut/ColorLutTextureConverter/MapColorValuesJob", feature = "OVRPassthroughColorLut+ColorLutTextureConverter+MapColorValuesJob")]
    struct OVRPassthroughColorLut_ColorLutTextureConverter_MapColorValuesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub settings: crate::GlobalNamespace::OVRPassthroughColorLut_ColorLutTextureConverter_TextureSettings,
            pub target: crate::Unity::Collections::NativeArray_1<u8>,
            pub source: crate::Unity::Collections::NativeArray_1<u8>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughColorLut+ColorLutTextureConverter+TextureSettings")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut/ColorLutTextureConverter/TextureSettings", feature = "OVRPassthroughColorLut+ColorLutTextureConverter+TextureSettings")]
    struct OVRPassthroughColorLut_ColorLutTextureConverter_TextureSettings {
        fields {
            pub _Width_k__BackingField: i32,
            pub _Height_k__BackingField: i32,
            pub _Resolution_k__BackingField: i32,
            pub _SlicesPerRow_k__BackingField: i32,
            pub _ChannelCount_k__BackingField: i32,
            pub _FlipY_k__BackingField: bool,
        }
        methods {
            inst fn _ctor(width: i32, height: i32, resolution: i32, slicesPerRow: i32, channelCount: i32, flipY: bool) = ".ctor";
            inst fn get_ChannelCount() -> i32;
            inst fn get_FlipY() -> bool;
            inst fn get_Height() -> i32;
            inst fn get_Resolution() -> i32;
            inst fn get_SlicesPerRow() -> i32;
            inst fn get_Width() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughColorLut+CreateState")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut/CreateState")]
    enum OVRPassthroughColorLut_CreateState: i32 {
        Created = 2i32,
        Invalid = 0i32,
        Pending = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughColorLut+WriteColorsAsBytesJob")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughColorLut/WriteColorsAsBytesJob", feature = "OVRPassthroughColorLut+WriteColorsAsBytesJob")]
    struct OVRPassthroughColorLut_WriteColorsAsBytesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub target: crate::Unity::Collections::NativeArray_1<u8>,
            pub source: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Color>,
            pub channelCount: i32,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
