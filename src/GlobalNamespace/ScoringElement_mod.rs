use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoringElement")]
cordl_type! {
    #[il2cpp("", "ScoringElement", feature = "ScoringElement")]
    class ScoringElement: __il::Il2CppObject, contract = ScoringElement_Methods {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>,
        }
        fields {
            pub _noteData_k__BackingField: __il::Gc<crate::GlobalNamespace::NoteData>,
            pub _multiplier_k__BackingField: i32,
            pub _maxMultiplier_k__BackingField: i32,
            pub _isFinished_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "ScoringElement+Pool_1")]
            pub Pool_1<T> = crate::GlobalNamespace::ScoringElement_Pool_1<T>;
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::GlobalNamespace::ScoringElement>) -> i32;
            ctor fn New();
            virtual(9) fn Reinitialize();
            inst fn SetMultipliers(multiplier: i32, maxMultiplier: i32);
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_cutScore() -> i32;
            abstract(8) fn get_executionOrder() -> i32;
            inst fn get_isFinished() -> bool;
            inst fn get_maxMultiplier() -> i32;
            inst fn get_maxPossibleCutScore() -> i32;
            inst fn get_multiplier() -> i32;
            abstract(7) fn get_multiplierEventType() -> crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
            inst fn get_noteData() -> __il::Gc<crate::GlobalNamespace::NoteData>;
            inst fn get_time() -> f32;
            abstract(6) fn get_wouldBeCorrectCutBestPossibleMultiplierEventType() -> crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
            inst fn set_isFinished(value: bool);
            inst fn set_maxMultiplier(value: i32);
            inst fn set_multiplier(value: i32);
            inst fn set_noteData(value: __il::Gc<crate::GlobalNamespace::NoteData>);
        }
    }
}
#[cfg(feature = "cordl_class_ScoringElement+Pool_1")]
cordl_type! {
    #[il2cpp("", "ScoringElement/Pool`1", feature = "ScoringElement+Pool_1")]
    class ScoringElement_Pool_1<T>: crate::Zenject::MemoryPool_1<T> {
        methods {
            ctor fn New();
            virtual(23) fn Reinitialize(scoringElement: T);
            inst fn _ctor() = ".ctor";
        }
    }
}
