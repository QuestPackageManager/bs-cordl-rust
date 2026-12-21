use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimePropertyInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimePropertyInfo", feature = "System+Reflection+RuntimePropertyInfo")]
    class RuntimePropertyInfo: crate::System::Reflection::PropertyInfo {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub klass: crate::System::IntPtr,
            pub prop: crate::System::IntPtr,
            pub info: crate::System::Reflection::MonoPropertyInfo,
            pub cached: crate::System::Reflection::PInfo,
            pub cached_getter: __il::Gc<crate::System::Reflection::RuntimePropertyInfo_GetterAdapter>,
        }
        types {
            #[cfg(feature = "System+Reflection+RuntimePropertyInfo+GetterAdapter")]
            pub GetterAdapter = crate::System::Reflection::RuntimePropertyInfo_GetterAdapter;
            #[cfg(feature = "System+Reflection+RuntimePropertyInfo+Getter_2")]
            pub Getter_2<T, R> = crate::System::Reflection::RuntimePropertyInfo_Getter_2<T, R>;
            #[cfg(feature = "System+Reflection+RuntimePropertyInfo+StaticGetter_1")]
            pub StaticGetter_1<R> = crate::System::Reflection::RuntimePropertyInfo_StaticGetter_1<R>;
        }
        methods {
            inst fn CachePropertyInfo(flags: crate::System::Reflection::PInfo);
            inst fn FormatNameAndSig(serialization: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetDeclaringTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            virtual(22) fn GetGetMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(17) fn GetIndexParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn GetPropertyFromHandle(handle: crate::Mono::RuntimePropertyHandle, reflectedType: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            inst fn GetRuntimeModule() -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            virtual(25) fn GetSetMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(27) fn GetValue_BindingFlags_Binder_Il2CppArray_CultureInfo1(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            virtual(26) fn GetValue_Il2CppArray0(obj: __il::Gc<__il::Il2CppObject>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            static fn GetterAdapterFrame<T, R>(getter: __il::Gc<crate::System::Reflection::RuntimePropertyInfo_Getter_2<T, R>>, obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New();
            inst fn SerializationToString() -> __il::Gc<__il::Il2CppString>;
            virtual(29) fn SetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            static fn StaticGetterAdapterFrame<R>(getter: __il::Gc<crate::System::Reflection::RuntimePropertyInfo_StaticGetter_1<R>>, obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_BindingFlags() -> crate::System::Reflection::BindingFlags;
            virtual(18) fn get_CanRead() -> bool;
            virtual(19) fn get_CanWrite() -> bool;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            inst fn get_ReflectedTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            static fn get_metadata_token(monoProperty: __il::Gc<crate::System::Reflection::RuntimePropertyInfo>) -> i32;
            static fn get_property_info(prop: __il::Gc<crate::System::Reflection::RuntimePropertyInfo>, info: __il::ByRefMut<crate::System::Reflection::MonoPropertyInfo>, req_info: crate::System::Reflection::PInfo);
            static fn internal_from_handle_type(event_handle: crate::System::IntPtr, type_handle: crate::System::IntPtr) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+RuntimePropertyInfo+GetterAdapter")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimePropertyInfo/GetterAdapter", feature = "System+Reflection+RuntimePropertyInfo+GetterAdapter")]
    class RuntimePropertyInfo_GetterAdapter: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(_this: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+RuntimePropertyInfo+Getter_2")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimePropertyInfo/Getter`2", feature = "System+Reflection+RuntimePropertyInfo+Getter_2")]
    class RuntimePropertyInfo_Getter_2<T, R>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(_this: T) -> R;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+RuntimePropertyInfo+StaticGetter_1")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimePropertyInfo/StaticGetter`1", feature = "System+Reflection+RuntimePropertyInfo+StaticGetter_1")]
    class RuntimePropertyInfo_StaticGetter_1<R>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke() -> R;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
