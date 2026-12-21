use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+Watch_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "Watch`1", feature = "Meta+XR+ImmersiveDebugger+Manager+Watch_1")]
    class Watch_1<T>: crate::Meta::XR::ImmersiveDebugger::Manager::Watch {
        fields {
            pub _getter: __il::Gc<crate::System::Func_1<T>>,
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Manager+Watch_1+ToDisplayStringSignature")]
            pub ToDisplayStringSignature = crate::Meta::XR::ImmersiveDebugger::Manager::Watch_1_ToDisplayStringSignature<T>;
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            static fn ResetBuffer();
            static fn Setup(del: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch_1_ToDisplayStringSignature<T>>, numberOfValues: i32);
            static fn ToDisplayStrings(value: T) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) = ".ctor";
            static fn get_NumberOfDisplayStrings() -> i32;
            virtual(6) fn get_NumberOfValues() -> i32;
            static fn get_ToDisplayStringsDelegate() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch_1_ToDisplayStringSignature<T>>;
            virtual(4) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_Values() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn set_NumberOfDisplayStrings(value: i32);
            static fn set_ToDisplayStringsDelegate(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch_1_ToDisplayStringSignature<T>>);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+Watch_1+ToDisplayStringSignature")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "Watch`1/ToDisplayStringSignature", feature = "Meta+XR+ImmersiveDebugger+Manager+Watch_1+ToDisplayStringSignature")]
    class Watch_1_ToDisplayStringSignature<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(value: T, valuesContainer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(valuesContainer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(value: T, valuesContainer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
