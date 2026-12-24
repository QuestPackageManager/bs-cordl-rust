use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplierValuesRecorder")]
cordl_type! {
    #[il2cpp("", "MultiplierValuesRecorder", feature = "MultiplierValuesRecorder")]
    class MultiplierValuesRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _multiplierValues: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::MultiplierValuesRecorder_MultiplierValue>>,
        }
        types {
            #[cfg(feature = "MultiplierValuesRecorder+MultiplierValue")]
            pub MultiplierValue = crate::GlobalNamespace::MultiplierValuesRecorder_MultiplierValue;
        }
        methods {
            inst fn HandleScoreControllerMultiplierDidChange(multiplier: i32, multiplierProgress: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_multiplierValues() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::MultiplierValuesRecorder_MultiplierValue>>;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplierValuesRecorder+MultiplierValue")]
cordl_type! {
    #[il2cpp("", "MultiplierValuesRecorder/MultiplierValue", feature = "MultiplierValuesRecorder+MultiplierValue")]
    struct MultiplierValuesRecorder_MultiplierValue {
        fields {
            pub multiplier: i32,
            pub _cordl_time: f32,
        }
        methods {
            inst fn _ctor(multiplier: i32, _cordl_time: f32) = ".ctor";
        }
    }
}
