use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PathVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PathVisitor", feature = "Unity+Properties+PathVisitor")]
    class PathVisitor: __il::Il2CppObject, contract = PathVisitor_Methods {
        implements {
            crate::Unity::Properties::IPropertyBagVisitor,
            crate::Unity::Properties::IPropertyVisitor,
        }
        fields {
            pub m_PathIndex: i32,
            pub _Path_k__BackingField: crate::Unity::Properties::PropertyPath,
            pub _Property_k__BackingField: __il::Gc<crate::Unity::Properties::IProperty>,
            pub _ReadonlyVisit_k__BackingField: bool,
            pub _ReturnCode_k__BackingField: crate::Unity::Properties::VisitReturnCode,
        }
        types {
            #[cfg(feature = "Unity+Properties+PathVisitor+PropertyScope")]
            pub PropertyScope = crate::Unity::Properties::PathVisitor_PropertyScope;
        }
        methods {
            ctor fn New();
            virtual(6) fn Reset();
            inst fn Unity_Properties_IPropertyBagVisitor_Visit<TContainer>(properties: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyBagVisitor.Visit";
            inst fn Unity_Properties_IPropertyVisitor_Visit<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyVisitor.Visit";
            virtual(7) fn VisitPath<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>, value: __il::ByRefMut<TValue>);
            inst fn _ctor() = ".ctor";
            inst fn get_Path() -> crate::Unity::Properties::PropertyPath;
            inst fn get_Property() -> __il::Gc<crate::Unity::Properties::IProperty>;
            inst fn get_ReadonlyVisit() -> bool;
            inst fn get_ReturnCode() -> crate::Unity::Properties::VisitReturnCode;
            inst fn set_Path(value: crate::Unity::Properties::PropertyPath);
            inst fn set_Property(value: __il::Gc<crate::Unity::Properties::IProperty>);
            inst fn set_ReadonlyVisit(value: bool);
            inst fn set_ReturnCode(value: crate::Unity::Properties::VisitReturnCode);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+PathVisitor+PropertyScope")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PathVisitor/PropertyScope", feature = "Unity+Properties+PathVisitor+PropertyScope")]
    struct PathVisitor_PropertyScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Visitor: __il::Gc<crate::Unity::Properties::PathVisitor>,
            pub m_Property: __il::Gc<crate::Unity::Properties::IProperty>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(visitor: __il::Gc<crate::Unity::Properties::PathVisitor>, property: __il::Gc<crate::Unity::Properties::IProperty>) = ".ctor";
        }
    }
}
