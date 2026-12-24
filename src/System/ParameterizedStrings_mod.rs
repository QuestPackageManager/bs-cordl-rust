use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParameterizedStrings")]
cordl_type! {
    #[il2cpp("System", "ParameterizedStrings", feature = "System+ParameterizedStrings")]
    class ParameterizedStrings: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+ParameterizedStrings+FormatParam")]
            pub FormatParam = crate::System::ParameterizedStrings_FormatParam;
            #[cfg(feature = "System+ParameterizedStrings+LowLevelStack")]
            pub LowLevelStack = crate::System::ParameterizedStrings_LowLevelStack;
        }
        methods {
            static fn AsBool(i: i32) -> bool;
            static fn AsInt(b: bool) -> i32;
            static fn Evaluate(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>) -> __il::Gc<__il::Il2CppString>;
            static fn EvaluateInternal(format: __il::Gc<__il::Il2CppString>, pos: __il::ByRefMut<i32>, args: __il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>, stack: __il::Gc<crate::System::ParameterizedStrings_LowLevelStack>, dynamicVars: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>>, staticVars: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatPrintF(format: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDynamicOrStaticVariables(c: __il::Il2CppChar, dynamicVars: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>>, staticVars: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>>, index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>;
            static fn StringFromAsciiBytes(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            static fn snprintf_Il2CppString0(str: __il::Gc<__il::Il2CppObject>, _cordl_size: crate::System::IntPtr, format: __il::Gc<__il::Il2CppString>, arg1: __il::Gc<__il::Il2CppString>) -> i32 = "snprintf";
            static fn snprintf_i32_1(str: __il::Gc<__il::Il2CppObject>, _cordl_size: crate::System::IntPtr, format: __il::Gc<__il::Il2CppString>, arg1: i32) -> i32 = "snprintf";
        }
    }
}
#[cfg(feature = "cordl_class_System+ParameterizedStrings+FormatParam")]
cordl_type! {
    #[il2cpp("System", "ParameterizedStrings/FormatParam", feature = "System+ParameterizedStrings+FormatParam")]
    struct ParameterizedStrings_FormatParam {
        fields {
            pub _int32: i32,
            pub _string: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor_Il2CppString1(intValue: i32, stringValue: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
            inst fn get_Int32() -> i32;
            inst fn get_Object() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_String() -> __il::Gc<__il::Il2CppString>;
            static fn op_Implicit(value: i32) -> crate::System::ParameterizedStrings_FormatParam;
        }
    }
}
#[cfg(feature = "cordl_class_System+ParameterizedStrings+LowLevelStack")]
cordl_type! {
    #[il2cpp("System", "ParameterizedStrings/LowLevelStack", feature = "System+ParameterizedStrings+LowLevelStack")]
    class ParameterizedStrings_LowLevelStack: __il::Il2CppObject {
        fields {
            pub _arr: __il::Gc<__il::Il2CppArray<crate::System::ParameterizedStrings_FormatParam>>,
            pub _count: i32,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn Pop() -> crate::System::ParameterizedStrings_FormatParam;
            inst fn Push(item: crate::System::ParameterizedStrings_FormatParam);
            inst fn _ctor() = ".ctor";
        }
    }
}
