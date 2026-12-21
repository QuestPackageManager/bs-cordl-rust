use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectContext")]
cordl_type! {
    #[il2cpp("Zenject", "InjectContext", feature = "Zenject+InjectContext")]
    class InjectContext: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _bindingId: crate::Zenject::BindingId,
            pub _objectType: __il::Gc<crate::System::Type>,
            pub _parentContext: __il::Gc<crate::Zenject::InjectContext>,
            pub _objectInstance: __il::Gc<__il::Il2CppObject>,
            pub _memberName: __il::Gc<__il::Il2CppString>,
            pub _optional: bool,
            pub _sourceType: crate::Zenject::InjectSources,
            pub _fallBackValue: __il::Gc<__il::Il2CppObject>,
            pub _concreteIdentifier: __il::Gc<__il::Il2CppObject>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn Clone() -> __il::Gc<crate::Zenject::InjectContext>;
            inst fn CreateSubContext_Il2CppObject1(memberType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::InjectContext> = "CreateSubContext";
            inst fn CreateSubContext_Type0(memberType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectContext> = "CreateSubContext";
            inst fn Dispose();
            inst fn GetObjectGraphString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_DiContainer_Type1(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>);
            ctor fn New_DiContainer_Type_Il2CppObject2(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>);
            ctor fn New_DiContainer_Type_Il2CppObject__cordl_bool3(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, optional: bool);
            inst fn Reset();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_DiContainer_Type1(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_DiContainer_Type_Il2CppObject2(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_DiContainer_Type_Il2CppObject__cordl_bool3(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, optional: bool) = ".ctor";
            inst fn get_AllObjectTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn get_BindingId() -> crate::Zenject::BindingId;
            inst fn get_ConcreteIdentifier() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_FallBackValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Identifier() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_MemberName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MemberType() -> __il::Gc<crate::System::Type>;
            inst fn get_ObjectInstance() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
            inst fn get_Optional() -> bool;
            inst fn get_ParentContext() -> __il::Gc<crate::Zenject::InjectContext>;
            inst fn get_ParentContexts() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::InjectContext>>>;
            inst fn get_ParentContextsAndSelf() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::InjectContext>>>;
            inst fn get_SourceType() -> crate::Zenject::InjectSources;
            inst fn set_ConcreteIdentifier(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Container(value: __il::Gc<crate::Zenject::DiContainer>);
            inst fn set_FallBackValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Identifier(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_MemberName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_MemberType(value: __il::Gc<crate::System::Type>);
            inst fn set_ObjectInstance(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_ObjectType(value: __il::Gc<crate::System::Type>);
            inst fn set_Optional(value: bool);
            inst fn set_ParentContext(value: __il::Gc<crate::Zenject::InjectContext>);
            inst fn set_SourceType(value: crate::Zenject::InjectSources);
        }
    }
}
