use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeLinearLayout")]
cordl_type! {
    #[il2cpp("", "CompositeLinearLayout", feature = "CompositeLinearLayout")]
    class CompositeLinearLayout: crate::GlobalNamespace::CompositeLayoutBase {
        methods {
            virtual(4) fn Apply(childTransforms: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::Transform>>>, numberOfElements: i32, sameIdElements: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
