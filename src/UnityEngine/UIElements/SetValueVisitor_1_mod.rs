use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SetValueVisitor_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SetValueVisitor`1", feature = "UnityEngine+UIElements+SetValueVisitor_1")]
    class SetValueVisitor_1<TSrcValue>: crate::Unity::Properties::PathVisitor {
        fields {
            pub Value: TSrcValue,
            pub _group_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>,
        }
        methods {
            ctor fn New();
            virtual(6) fn Reset();
            virtual(7) fn VisitPath<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>, value: __il::ByRefMut<TValue>);
            inst fn _ctor() = ".ctor";
            inst fn get_group() -> __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>;
            inst fn set_group(value: __il::Gc<crate::UnityEngine::UIElements::ConverterGroup>);
        }
    }
}
