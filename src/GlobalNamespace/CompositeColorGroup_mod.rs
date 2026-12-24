use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeColorGroup")]
cordl_type! {
    #[il2cpp("", "CompositeColorGroup", feature = "CompositeColorGroup")]
    class CompositeColorGroup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorTargets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightWithIdMonoBehaviour>>>,
        }
        types {
            #[cfg(feature = "CompositeColorGroup+AssignMethod")]
            pub AssignMethod = crate::GlobalNamespace::CompositeColorGroup_AssignMethod;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorTargets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightWithIdMonoBehaviour>>>;
        }
    }
}
#[cfg(feature = "cordl_class_CompositeColorGroup+AssignMethod")]
cordl_type! {
    #[il2cpp("", "CompositeColorGroup/AssignMethod")]
    enum CompositeColorGroup_AssignMethod: i32 {
        Ignore = 2i32,
        Incremental = 1i32,
        Static = 0i32,
    }
}
