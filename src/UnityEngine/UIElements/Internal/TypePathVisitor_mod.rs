use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+TypePathVisitor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "TypePathVisitor", feature = "UnityEngine+UIElements+Internal+TypePathVisitor")]
    class TypePathVisitor: __il::Il2CppObject {
        implements {
            crate::Unity::Properties::IPropertyBagVisitor,
            crate::Unity::Properties::IPropertyVisitor,
            crate::Unity::Properties::ITypeVisitor,
        }
        fields {
            pub _Path_k__BackingField: crate::Unity::Properties::PropertyPath,
            pub _resolvedType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _ReturnCode_k__BackingField: crate::Unity::Properties::VisitReturnCode,
            pub m_LastType: __il::Gc<crate::System::Type>,
            pub m_PathIndex: i32,
        }
        methods {
            static fn GetElementType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            inst fn IsLastPartReached() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn Unity_Properties_IPropertyBagVisitor_Visit<TContainer>(properties: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyBagVisitor.Visit";
            inst fn Unity_Properties_IPropertyVisitor_Visit<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyVisitor.Visit";
            inst fn Unity_Properties_ITypeVisitor_Visit<TContainer>() = "Unity.Properties.ITypeVisitor.Visit";
            inst fn _ctor() = ".ctor";
            inst fn get_Path() -> crate::Unity::Properties::PropertyPath;
            inst fn get_ReturnCode() -> crate::Unity::Properties::VisitReturnCode;
            inst fn set_Path(value: crate::Unity::Properties::PropertyPath);
            inst fn set_ReturnCode(value: crate::Unity::Properties::VisitReturnCode);
            inst fn set_resolvedType(value: __il::Gc<crate::System::Type>);
        }
    }
}
