use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DefaultBinder")]
cordl_type! {
    #[il2cpp("System", "DefaultBinder", feature = "System+DefaultBinder")]
    class DefaultBinder: crate::System::Reflection::Binder {
        types {
            #[cfg(feature = "System+DefaultBinder+BinderState")]
            pub BinderState = crate::System::DefaultBinder_BinderState;
            #[cfg(feature = "System+DefaultBinder+Primitives")]
            pub Primitives = crate::System::DefaultBinder_Primitives;
        }
        methods {
            virtual(4) fn BindToField(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>, value: __il::Gc<__il::Il2CppObject>, cultureInfo: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<crate::System::Reflection::FieldInfo>;
            virtual(5) fn BindToMethod(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodBase>>>, args: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>, cultureInfo: __il::Gc<crate::System::Globalization::CultureInfo>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, state: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn CanChangePrimitive(source: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>) -> bool;
            static fn CanConvertPrimitive(source: __il::Gc<crate::System::RuntimeType>, target: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn CanConvertPrimitiveObjectToType(source: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn CanPrimitiveWiden(source: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ChangeType(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, cultureInfo: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject>;
            static fn CompareMethodSig(m1: __il::Gc<crate::System::Reflection::MethodBase>, m2: __il::Gc<crate::System::Reflection::MethodBase>) -> bool;
            static fn CompareMethodSigAndName(m1: __il::Gc<crate::System::Reflection::MethodBase>, m2: __il::Gc<crate::System::Reflection::MethodBase>) -> bool;
            static fn CreateParamOrder(paramOrder: __il::Gc<__il::Il2CppArray<i32>>, pars: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> bool;
            static fn ExactBinding(_cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodBase>>>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn ExactPropertyBinding(_cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>, returnType: __il::Gc<crate::System::Type>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            static fn FindMostDerivedNewSlotMeth(_cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodBase>>>, cMatches: i32) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn FindMostSpecific(p1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, paramOrder1: __il::Gc<__il::Il2CppArray<i32>>, paramArrayType1: __il::Gc<crate::System::Type>, p2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, paramOrder2: __il::Gc<__il::Il2CppArray<i32>>, paramArrayType2: __il::Gc<crate::System::Type>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> i32;
            static fn FindMostSpecificField(cur1: __il::Gc<crate::System::Reflection::FieldInfo>, cur2: __il::Gc<crate::System::Reflection::FieldInfo>) -> i32;
            static fn FindMostSpecificMethod(m1: __il::Gc<crate::System::Reflection::MethodBase>, paramOrder1: __il::Gc<__il::Il2CppArray<i32>>, paramArrayType1: __il::Gc<crate::System::Type>, m2: __il::Gc<crate::System::Reflection::MethodBase>, paramOrder2: __il::Gc<__il::Il2CppArray<i32>>, paramArrayType2: __il::Gc<crate::System::Type>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> i32;
            static fn FindMostSpecificProperty(cur1: __il::Gc<crate::System::Reflection::PropertyInfo>, cur2: __il::Gc<crate::System::Reflection::PropertyInfo>) -> i32;
            static fn FindMostSpecificType(c1: __il::Gc<crate::System::Type>, c2: __il::Gc<crate::System::Type>, t: __il::Gc<crate::System::Type>) -> i32;
            static fn GetHierarchyDepth(t: __il::Gc<crate::System::Type>) -> i32;
            ctor fn New();
            virtual(7) fn ReorderArgumentArray(args: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>, state: __il::Gc<__il::Il2CppObject>);
            static fn ReorderParams(paramOrder: __il::Gc<__il::Il2CppArray<i32>>, vars: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn SelectMethod(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodBase>>>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            virtual(9) fn SelectProperty(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>, returnType: __il::Gc<crate::System::Type>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+DefaultBinder+BinderState")]
cordl_type! {
    #[il2cpp("System", "DefaultBinder/BinderState", feature = "System+DefaultBinder+BinderState")]
    class DefaultBinder_BinderState: __il::Il2CppObject {
        fields {
            pub m_argsMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_originalSize: i32,
            pub m_isParamArray: bool,
        }
        methods {
            ctor fn New(argsMap: __il::Gc<__il::Il2CppArray<i32>>, originalSize: i32, isParamArray: bool);
            inst fn _ctor(argsMap: __il::Gc<__il::Il2CppArray<i32>>, originalSize: i32, isParamArray: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+DefaultBinder+Primitives")]
cordl_type! {
    #[il2cpp("System", "DefaultBinder/Primitives")]
    enum DefaultBinder_Primitives: i32 {
        Boolean = 8i32,
        Byte = 64i32,
        Char = 16i32,
        DateTime = 65536i32,
        Decimal = 32768i32,
        Double = 16384i32,
        Int16 = 128i32,
        Int32 = 512i32,
        Int64 = 2048i32,
        SByte = 32i32,
        Single = 8192i32,
        String = 262144i32,
        UInt16 = 256i32,
        UInt32 = 1024i32,
        UInt64 = 4096i32,
    }
}
