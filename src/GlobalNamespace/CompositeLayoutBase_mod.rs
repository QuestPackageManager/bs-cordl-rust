use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeLayoutBase")]
cordl_type! {
    #[il2cpp("", "CompositeLayoutBase", feature = "CompositeLayoutBase")]
    class CompositeLayoutBase: __il::Il2CppObject, contract = CompositeLayoutBase_Methods {
        fields {
            pub _childParent: __il::Gc<crate::UnityEngine::Transform>,
            pub _prefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _count: i32,
        }
        methods {
            virtual(4) fn Apply(childTransforms: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::Transform>>>, numberOfElements: i32, sameIdElements: i32);
            inst fn CopyBaseStateFrom(source: __il::Gc<crate::GlobalNamespace::CompositeLayoutBase>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_childParent() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_count() -> i32;
            inst fn get_prefab() -> __il::Gc<crate::UnityEngine::GameObject>;
        }
    }
}
