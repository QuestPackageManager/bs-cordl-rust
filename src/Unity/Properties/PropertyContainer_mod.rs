use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyContainer")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyContainer", feature = "Unity+Properties+PropertyContainer")]
    class PropertyContainer: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Properties+PropertyContainer+GetPropertyVisitor")]
            pub GetPropertyVisitor = crate::Unity::Properties::PropertyContainer_GetPropertyVisitor;
            #[cfg(feature = "Unity+Properties+PropertyContainer+GetValueVisitor_1")]
            pub GetValueVisitor_1<TSrcValue> = crate::Unity::Properties::PropertyContainer_GetValueVisitor_1<TSrcValue>;
        }
        methods {
            static fn Accept<TContainer>(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<TContainer>, parameters: crate::Unity::Properties::VisitParameters);
            static fn TryAccept_ByRefMut_VisitParameters1<TContainer>(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<TContainer>, returnCode: __il::ByRefMut<crate::Unity::Properties::VisitReturnCode>, parameters: crate::Unity::Properties::VisitParameters) -> bool = "TryAccept";
            static fn TryAccept_VisitParameters0<TContainer>(visitor: __il::Gc<crate::Unity::Properties::IPropertyBagVisitor>, container: __il::ByRefMut<TContainer>, parameters: crate::Unity::Properties::VisitParameters) -> bool = "TryAccept";
            static fn TryGetProperty_ByRefMut1<TContainer>(container: __il::ByRefMut<TContainer>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty>>, returnCode: __il::ByRefMut<crate::Unity::Properties::VisitReturnCode>) -> bool = "TryGetProperty";
            static fn TryGetProperty_ByRefMut_ByRef_ByRefMut0<TContainer>(container: __il::ByRefMut<TContainer>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty>>) -> bool = "TryGetProperty";
            static fn TryGetValue_ByRef_ByRefMut1<TContainer, TValue>(container: __il::ByRefMut<TContainer>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>, value: __il::ByRefMut<TValue>, returnCode: __il::ByRefMut<crate::Unity::Properties::VisitReturnCode>) -> bool = "TryGetValue";
            static fn TryGetValue_Il2CppString0<TContainer, TValue>(container: __il::ByRefMut<TContainer>, name: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<TValue>) -> bool = "TryGetValue";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+PropertyContainer+GetPropertyVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyContainer/GetPropertyVisitor", feature = "Unity+Properties+PropertyContainer+GetPropertyVisitor")]
    class PropertyContainer_GetPropertyVisitor: crate::Unity::Properties::PathVisitor {
        fields {
            pub Property: __il::Gc<crate::Unity::Properties::IProperty>,
        }
        methods {
            ctor fn New();
            virtual(6) fn Reset();
            virtual(7) fn VisitPath<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>, value: __il::ByRefMut<TValue>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+PropertyContainer+GetValueVisitor_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyContainer/GetValueVisitor`1", feature = "Unity+Properties+PropertyContainer+GetValueVisitor_1")]
    class PropertyContainer_GetValueVisitor_1<TSrcValue>: crate::Unity::Properties::PathVisitor {
        fields {
            pub Value: TSrcValue,
        }
        methods {
            ctor fn New();
            virtual(6) fn Reset();
            virtual(7) fn VisitPath<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>, value: __il::ByRefMut<TValue>);
            inst fn _ctor() = ".ctor";
        }
    }
}
