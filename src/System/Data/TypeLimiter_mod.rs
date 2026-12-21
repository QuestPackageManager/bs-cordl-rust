use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+TypeLimiter")]
cordl_type! {
    #[il2cpp("System.Data", "TypeLimiter", feature = "System+Data+TypeLimiter")]
    class TypeLimiter: __il::Il2CppObject {
        fields {
            pub m_instanceScope: __il::Gc<crate::System::Data::TypeLimiter_Scope>,
        }
        types {
            #[cfg(feature = "System+Data+TypeLimiter+Scope")]
            pub Scope = crate::System::Data::TypeLimiter_Scope;
        }
        methods {
            static fn Capture() -> __il::Gc<crate::System::Data::TypeLimiter>;
            static fn EnsureTypeIsAllowed(_cordl_type: __il::Gc<crate::System::Type>, capturedLimiter: __il::Gc<crate::System::Data::TypeLimiter>);
            static fn EnterRestrictedScope_DataSet0(dataSet: __il::Gc<crate::System::Data::DataSet>) -> __il::Gc<crate::System::IDisposable> = "EnterRestrictedScope";
            static fn EnterRestrictedScope_DataTable1(dataTable: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::IDisposable> = "EnterRestrictedScope";
            static fn GetPreviouslyDeclaredDataTypes_DataSet1(dataSet: __il::Gc<crate::System::Data::DataSet>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>> = "GetPreviouslyDeclaredDataTypes";
            static fn GetPreviouslyDeclaredDataTypes_DataTable0(dataTable: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>> = "GetPreviouslyDeclaredDataTypes";
            ctor fn New(scope: __il::Gc<crate::System::Data::TypeLimiter_Scope>);
            inst fn _ctor(scope: __il::Gc<crate::System::Data::TypeLimiter_Scope>) = ".ctor";
            static fn get_IsTypeLimitingDisabled() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+TypeLimiter+Scope")]
cordl_type! {
    #[il2cpp("System.Data", "TypeLimiter/Scope", feature = "System+Data+TypeLimiter+Scope")]
    class TypeLimiter_Scope: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_allowedTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>,
            pub m_previousScope: __il::Gc<crate::System::Data::TypeLimiter_Scope>,
        }
        methods {
            inst fn Dispose();
            inst fn IsAllowedType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsTypeUnconditionallyAllowed(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New(previousScope: __il::Gc<crate::System::Data::TypeLimiter_Scope>, allowedTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(previousScope: __il::Gc<crate::System::Data::TypeLimiter_Scope>, allowedTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
