use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+NativeObjectSecurity")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "NativeObjectSecurity", feature = "System+Security+AccessControl+NativeObjectSecurity")]
    class NativeObjectSecurity: crate::System::Security::AccessControl::CommonObjectSecurity, contract = NativeObjectSecurity_Methods {
        fields {
            pub exception_from_error_code: __il::Gc<crate::System::Security::AccessControl::NativeObjectSecurity_ExceptionFromErrorCode>,
        }
        types {
            #[cfg(feature = "System+Security+AccessControl+NativeObjectSecurity+ExceptionFromErrorCode")]
            pub ExceptionFromErrorCode = crate::System::Security::AccessControl::NativeObjectSecurity_ExceptionFromErrorCode;
        }
        methods {
            inst fn ClearAccessControlSectionsModified();
            static fn DefaultExceptionFromErrorCode(errorCode: i32, name: __il::Gc<__il::Il2CppString>, handle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Exception>;
            virtual(6) fn InternalGet(name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) -> i32;
            ctor fn New_Il2CppString_AccessControlSections1(isContainer: bool, resourceType: crate::System::Security::AccessControl::ResourceType, name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections);
            ctor fn New_Il2CppString_AccessControlSections_NativeObjectSecurity_ExceptionFromErrorCode_Il2CppObject2(isContainer: bool, resourceType: crate::System::Security::AccessControl::ResourceType, name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections, exceptionFromErrorCode: __il::Gc<crate::System::Security::AccessControl::NativeObjectSecurity_ExceptionFromErrorCode>, exceptionContext: __il::Gc<__il::Il2CppObject>);
            ctor fn New_NativeObjectSecurity_ExceptionFromErrorCode_Il2CppObject0(isContainer: bool, resourceType: crate::System::Security::AccessControl::ResourceType, exceptionFromErrorCode: __il::Gc<crate::System::Security::AccessControl::NativeObjectSecurity_ExceptionFromErrorCode>, exceptionContext: __il::Gc<__il::Il2CppObject>);
            inst fn RaiseExceptionOnFailure(errorCode: i32, name: __il::Gc<__il::Il2CppString>, handle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, context: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_Il2CppString_AccessControlSections1(isContainer: bool, resourceType: crate::System::Security::AccessControl::ResourceType, name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) = ".ctor";
            inst fn _ctor_Il2CppString_AccessControlSections_NativeObjectSecurity_ExceptionFromErrorCode_Il2CppObject2(isContainer: bool, resourceType: crate::System::Security::AccessControl::ResourceType, name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections, exceptionFromErrorCode: __il::Gc<crate::System::Security::AccessControl::NativeObjectSecurity_ExceptionFromErrorCode>, exceptionContext: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_NativeObjectSecurity_ExceptionFromErrorCode_Il2CppObject0(isContainer: bool, resourceType: crate::System::Security::AccessControl::ResourceType, exceptionFromErrorCode: __il::Gc<crate::System::Security::AccessControl::NativeObjectSecurity_ExceptionFromErrorCode>, exceptionContext: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Security+AccessControl+NativeObjectSecurity+ExceptionFromErrorCode"
)]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "NativeObjectSecurity/ExceptionFromErrorCode", feature = "System+Security+AccessControl+NativeObjectSecurity+ExceptionFromErrorCode")]
    class NativeObjectSecurity_ExceptionFromErrorCode: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(errorCode: i32, name: __il::Gc<__il::Il2CppString>, handle: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, context: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Exception>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
