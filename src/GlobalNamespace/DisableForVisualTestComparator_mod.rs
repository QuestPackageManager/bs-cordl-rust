use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableForVisualTestComparator")]
cordl_type! {
    #[il2cpp("", "DisableForVisualTestComparator", feature = "DisableForVisualTestComparator")]
    class DisableForVisualTestComparator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _disableEntireGameObject: bool,
            pub _disableSpecificComponents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>,
        }
        methods {
            inst fn Init(determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDeterminismSet(isDeterministic: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
