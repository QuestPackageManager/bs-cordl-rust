use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredSliderController")]
cordl_type! {
    #[il2cpp("", "MirroredSliderController", feature = "MirroredSliderController")]
    class MirroredSliderController: crate::GlobalNamespace::SliderControllerBase, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ISliderDidStartDissolvingEvent,
        }
        fields {
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _followedSlider: __il::Gc<crate::GlobalNamespace::SliderController>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _followedTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        types {
            #[cfg(feature = "MirroredSliderController+Pool")]
            pub Pool = crate::GlobalNamespace::MirroredSliderController_Pool;
        }
        methods {
            inst fn Awake();
            inst fn Dissolve(duration: f32);
            inst fn HandleSliderDidStartDissolving(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>, duration: f32);
            inst fn Mirror(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RemoveListeners();
            inst fn Update();
            inst fn UpdateMaterialPropertyBlock(timeSinceHeadNoteJump: f32);
            inst fn _ctor() = ".ctor";
            inst fn set_hide(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_MirroredSliderController+Pool")]
cordl_type! {
    #[il2cpp("", "MirroredSliderController/Pool", feature = "MirroredSliderController+Pool")]
    class MirroredSliderController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MirroredSliderController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
