use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureProcessor3D")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3D", feature = "TextureProcessor3D")]
    class TextureProcessor3D: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _textureGenCompute: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _writeTexturesCompute: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub _inputTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub _rowSize: i32,
            pub _columnSize: i32,
            pub _depthSize: i32,
            pub _presetArray: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::TextureProcessor3D_MotionPreset>>,
            pub _activePresetIndex: i32,
            pub _activePresetIndexOld: i32,
            pub _MaterialsUsingOutput: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub _matrices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub _numInstances: i32,
            pub _animationTextureA: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _animationTextureB: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _animationTextureC: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _animationTextureD: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _animationTextureOut: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _textureArrayLength: i32,
            pub _testMaterialArrayCount: i32,
            pub _kernelIndexMax: i32,
            pub _activePresetChangeIntention: crate::GlobalNamespace::TextureProcessor3D_MotionPresetChangeIntention,
        }
        types {
            #[cfg(feature = "TextureProcessor3D+ChannelParams")]
            pub ChannelParams = crate::GlobalNamespace::TextureProcessor3D_ChannelParams;
            #[cfg(feature = "TextureProcessor3D+ChannelParamsChangeIntention")]
            pub ChannelParamsChangeIntention = crate::GlobalNamespace::TextureProcessor3D_ChannelParamsChangeIntention;
            #[cfg(feature = "TextureProcessor3D+ComputeKernel")]
            pub ComputeKernel = crate::GlobalNamespace::TextureProcessor3D_ComputeKernel;
            #[cfg(feature = "TextureProcessor3D+MotionPreset")]
            pub MotionPreset = crate::GlobalNamespace::TextureProcessor3D_MotionPreset;
            #[cfg(feature = "TextureProcessor3D+MotionPresetChangeIntention")]
            pub MotionPresetChangeIntention = crate::GlobalNamespace::TextureProcessor3D_MotionPresetChangeIntention;
        }
        methods {
            inst fn AnimateChannel(channel: __il::ByRefMut<crate::GlobalNamespace::TextureProcessor3D_ChannelParams>, outputTexture: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn AnimateTextures();
            inst fn ApplyIntention();
            inst fn Awake();
            static fn CreateTexture(sizeX: i32, sizeY: i32, sizeZ: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetKernelName(kernel: crate::GlobalNamespace::TextureProcessor3D_ComputeKernel) -> __il::Gc<__il::Il2CppString>;
            inst fn LateUpdate();
            inst fn ModifyGridSize(rowSizeDelta: i32, columnSizeDelta: i32, depthSizeDelta: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn ReleaseTextures();
            inst fn Step();
            inst fn UpdateBuffers();
            static fn _ApplyIntention_g__ApplyChannelIntention_163_0(channel: __il::ByRefMut<crate::GlobalNamespace::TextureProcessor3D_ChannelParams>, channelIntention: __il::ByRefMut<crate::GlobalNamespace::TextureProcessor3D_ChannelParamsChangeIntention>) = "<ApplyIntention>g__ApplyChannelIntention|163_0";
            static fn _ApplyIntention_g__ApplyParamIntention_163_1<T>(param: __il::ByRefMut<T>, intention: __il::ByRefMut<crate::System::Nullable_1<T>>) = "<ApplyIntention>g__ApplyParamIntention|163_1";
            inst fn _ctor() = ".ctor";
            inst fn get__activePreset() -> __il::ByRefMut<crate::GlobalNamespace::TextureProcessor3D_MotionPreset>;
            inst fn get_activePresetIndex() -> i32;
            inst fn get_columnSize() -> i32;
            inst fn get_computeKernelA() -> crate::GlobalNamespace::TextureProcessor3D_ComputeKernel;
            inst fn get_computeKernelB() -> crate::GlobalNamespace::TextureProcessor3D_ComputeKernel;
            inst fn get_computeKernelC() -> crate::GlobalNamespace::TextureProcessor3D_ComputeKernel;
            inst fn get_computeKernelD() -> crate::GlobalNamespace::TextureProcessor3D_ComputeKernel;
            inst fn get_depthSize() -> i32;
            inst fn get_inputTextureIndexA() -> i32;
            inst fn get_inputTextureIndexB() -> i32;
            inst fn get_inputTextureIndexC() -> i32;
            inst fn get_inputTextureIndexD() -> i32;
            inst fn get_outputOffsetA() -> f32;
            inst fn get_outputOffsetB() -> f32;
            inst fn get_outputOffsetC() -> f32;
            inst fn get_outputOffsetD() -> f32;
            inst fn get_param1A() -> f32;
            inst fn get_param1B() -> f32;
            inst fn get_param1C() -> f32;
            inst fn get_param1D() -> f32;
            inst fn get_param2A() -> f32;
            inst fn get_param2B() -> f32;
            inst fn get_param2C() -> f32;
            inst fn get_param2D() -> f32;
            inst fn get_phaseA() -> f32;
            inst fn get_phaseB() -> f32;
            inst fn get_phaseC() -> f32;
            inst fn get_phaseD() -> f32;
            inst fn get_rowSize() -> i32;
            inst fn get_spatialScaleA() -> f32;
            inst fn get_spatialScaleB() -> f32;
            inst fn get_spatialScaleC() -> f32;
            inst fn get_spatialScaleD() -> f32;
            inst fn get_speedA() -> f32;
            inst fn get_speedB() -> f32;
            inst fn get_speedC() -> f32;
            inst fn get_speedD() -> f32;
            inst fn set_activePresetIndex(value: i32);
            inst fn set_columnSize(value: i32);
            inst fn set_computeKernelA(value: crate::GlobalNamespace::TextureProcessor3D_ComputeKernel);
            inst fn set_computeKernelB(value: crate::GlobalNamespace::TextureProcessor3D_ComputeKernel);
            inst fn set_computeKernelC(value: crate::GlobalNamespace::TextureProcessor3D_ComputeKernel);
            inst fn set_computeKernelD(value: crate::GlobalNamespace::TextureProcessor3D_ComputeKernel);
            inst fn set_depthSize(value: i32);
            inst fn set_inputTextureIndexA(value: i32);
            inst fn set_inputTextureIndexB(value: i32);
            inst fn set_inputTextureIndexC(value: i32);
            inst fn set_inputTextureIndexD(value: i32);
            inst fn set_outputOffsetA(value: f32);
            inst fn set_outputOffsetB(value: f32);
            inst fn set_outputOffsetC(value: f32);
            inst fn set_outputOffsetD(value: f32);
            inst fn set_param1A(value: f32);
            inst fn set_param1B(value: f32);
            inst fn set_param1C(value: f32);
            inst fn set_param1D(value: f32);
            inst fn set_param2A(value: f32);
            inst fn set_param2B(value: f32);
            inst fn set_param2C(value: f32);
            inst fn set_param2D(value: f32);
            inst fn set_phaseA(value: f32);
            inst fn set_phaseB(value: f32);
            inst fn set_phaseC(value: f32);
            inst fn set_phaseD(value: f32);
            inst fn set_rowSize(value: i32);
            inst fn set_spatialScaleA(value: f32);
            inst fn set_spatialScaleB(value: f32);
            inst fn set_spatialScaleC(value: f32);
            inst fn set_spatialScaleD(value: f32);
            inst fn set_speedA(value: f32);
            inst fn set_speedB(value: f32);
            inst fn set_speedC(value: f32);
            inst fn set_speedD(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_TextureProcessor3D+ChannelParams")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3D/ChannelParams", feature = "TextureProcessor3D+ChannelParams")]
    struct TextureProcessor3D_ChannelParams {
        fields {
            pub _computeKernel: crate::GlobalNamespace::TextureProcessor3D_ComputeKernel,
            pub _inputTextureIndex: i32,
            pub _speed: f32,
            pub _spatialScale: f32,
            pub _phase: f32,
            pub _param1: f32,
            pub _param2: f32,
            pub _outputOffset: f32,
        }
    }
}
#[cfg(feature = "cordl_class_TextureProcessor3D+ChannelParamsChangeIntention")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3D/ChannelParamsChangeIntention", feature = "TextureProcessor3D+ChannelParamsChangeIntention")]
    struct TextureProcessor3D_ChannelParamsChangeIntention {
        fields {
            pub _computeKernel: crate::System::Nullable_1<crate::GlobalNamespace::TextureProcessor3D_ComputeKernel>,
            pub _inputTextureIndex: crate::System::Nullable_1<i32>,
            pub _speed: crate::System::Nullable_1<f32>,
            pub _spatialScale: crate::System::Nullable_1<f32>,
            pub _phase: crate::System::Nullable_1<f32>,
            pub _param1: crate::System::Nullable_1<f32>,
            pub _param2: crate::System::Nullable_1<f32>,
            pub _outputOffset: crate::System::Nullable_1<f32>,
        }
    }
}
#[cfg(feature = "cordl_class_TextureProcessor3D+ComputeKernel")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3D/ComputeKernel")]
    enum TextureProcessor3D_ComputeKernel: i32 {
        Constant = 0i32,
        CylindricalWave = 3i32,
        PerlinNoise3D = 5i32,
        PlanarWave = 2i32,
        Ramp3D = 6i32,
        RectRipple = 9i32,
        SphericalWave = 4i32,
        SplitPlane = 7i32,
        Texture = 1i32,
        TextureMaskAdd = 11i32,
        TextureMaskMult = 10i32,
        WaveRipple = 8i32,
    }
}
#[cfg(feature = "cordl_class_TextureProcessor3D+MotionPreset")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3D/MotionPreset", feature = "TextureProcessor3D+MotionPreset")]
    struct TextureProcessor3D_MotionPreset {
        fields {
            pub channelA: crate::GlobalNamespace::TextureProcessor3D_ChannelParams,
            pub channelB: crate::GlobalNamespace::TextureProcessor3D_ChannelParams,
            pub channelC: crate::GlobalNamespace::TextureProcessor3D_ChannelParams,
            pub channelD: crate::GlobalNamespace::TextureProcessor3D_ChannelParams,
        }
    }
}
#[cfg(feature = "cordl_class_TextureProcessor3D+MotionPresetChangeIntention")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3D/MotionPresetChangeIntention", feature = "TextureProcessor3D+MotionPresetChangeIntention")]
    struct TextureProcessor3D_MotionPresetChangeIntention {
        fields {
            pub channelA: crate::GlobalNamespace::TextureProcessor3D_ChannelParamsChangeIntention,
            pub channelB: crate::GlobalNamespace::TextureProcessor3D_ChannelParamsChangeIntention,
            pub channelC: crate::GlobalNamespace::TextureProcessor3D_ChannelParamsChangeIntention,
            pub channelD: crate::GlobalNamespace::TextureProcessor3D_ChannelParamsChangeIntention,
        }
    }
}
