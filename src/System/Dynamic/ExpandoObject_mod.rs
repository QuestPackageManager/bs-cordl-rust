use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject", feature = "System+Dynamic+ExpandoObject")]
    class ExpandoObject: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
            crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
            crate::System::Collections::IEnumerable,
            crate::System::ComponentModel::INotifyPropertyChanged,
            crate::System::Dynamic::IDynamicMetaObjectProvider,
        }
        fields {
            pub LockObject: __il::Gc<__il::Il2CppObject>,
            pub _data: __il::Gc<crate::System::Dynamic::ExpandoObject_ExpandoData>,
            pub _count: i32,
            pub _propertyChanged: __il::Gc<crate::System::ComponentModel::PropertyChangedEventHandler>,
        }
        types {
            #[cfg(feature = "System+Dynamic+ExpandoObject+ExpandoData")]
            pub ExpandoData = crate::System::Dynamic::ExpandoObject_ExpandoData;
            #[cfg(feature = "System+Dynamic+ExpandoObject+KeyCollection")]
            pub KeyCollection = crate::System::Dynamic::ExpandoObject_KeyCollection;
            #[cfg(feature = "System+Dynamic+ExpandoObject+KeyCollectionDebugView")]
            pub KeyCollectionDebugView = crate::System::Dynamic::ExpandoObject_KeyCollectionDebugView;
            #[cfg(feature = "System+Dynamic+ExpandoObject+MetaExpando")]
            pub MetaExpando = crate::System::Dynamic::ExpandoObject_MetaExpando;
            #[cfg(feature = "System+Dynamic+ExpandoObject+ValueCollection")]
            pub ValueCollection = crate::System::Dynamic::ExpandoObject_ValueCollection;
            #[cfg(feature = "System+Dynamic+ExpandoObject+ValueCollectionDebugView")]
            pub ValueCollectionDebugView = crate::System::Dynamic::ExpandoObject_ValueCollectionDebugView;
        }
        methods {
            inst fn ExpandoContainsKey(key: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetExpandoEnumerator(data: __il::Gc<crate::System::Dynamic::ExpandoObject_ExpandoData>, version: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>>;
            inst fn IsDeletedMember(index: i32) -> bool;
            ctor fn New();
            inst fn PromoteClass(oldClass: __il::Gc<__il::Il2CppObject>, newClass: __il::Gc<__il::Il2CppObject>);
            inst fn PromoteClassCore(oldClass: __il::Gc<crate::System::Dynamic::ExpandoClass>, newClass: __il::Gc<crate::System::Dynamic::ExpandoClass>) -> __il::Gc<crate::System::Dynamic::ExpandoObject_ExpandoData>;
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___Add(item: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___Clear() = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.Clear";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___Contains(item: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>>, arrayIndex: i32) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.CopyTo";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___Remove(item: crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.Remove";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___get_Count() -> i32 = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.get_Count";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_System_String_System_Object___get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.get_IsReadOnly";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__Add(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.Generic.IDictionary<System.String,System.Object>.Add";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__ContainsKey(key: __il::Gc<__il::Il2CppString>) -> bool = "System.Collections.Generic.IDictionary<System.String,System.Object>.ContainsKey";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__Remove(key: __il::Gc<__il::Il2CppString>) -> bool = "System.Collections.Generic.IDictionary<System.String,System.Object>.Remove";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__TryGetValue(key: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "System.Collections.Generic.IDictionary<System.String,System.Object>.TryGetValue";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__get_Item(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "System.Collections.Generic.IDictionary<System.String,System.Object>.get_Item";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>> = "System.Collections.Generic.IDictionary<System.String,System.Object>.get_Keys";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppObject>>> = "System.Collections.Generic.IDictionary<System.String,System.Object>.get_Values";
            inst fn System_Collections_Generic_IDictionary_System_String_System_Object__set_Item(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.Generic.IDictionary<System.String,System.Object>.set_Item";
            inst fn System_Collections_Generic_IEnumerable_System_Collections_Generic_KeyValuePair_System_String_System_Object___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>> = "System.Collections.Generic.IEnumerable<System.Collections.Generic.KeyValuePair<System.String,System.Object>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Dynamic_IDynamicMetaObjectProvider_GetMetaObject(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "System.Dynamic.IDynamicMetaObjectProvider.GetMetaObject";
            inst fn TryAddMember(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn TryDeleteValue(indexClass: __il::Gc<__il::Il2CppObject>, index: i32, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool, deleteValue: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn TryGetValue(indexClass: __il::Gc<__il::Il2CppObject>, index: i32, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn TryGetValueForKey(key: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn TrySetValue(indexClass: __il::Gc<__il::Il2CppObject>, index: i32, value: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool, add: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_Class() -> __il::Gc<crate::System::Dynamic::ExpandoClass>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject+ExpandoData")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject/ExpandoData", feature = "System+Dynamic+ExpandoObject+ExpandoData")]
    class ExpandoObject_ExpandoData: __il::Il2CppObject {
        fields {
            pub Class: __il::Gc<crate::System::Dynamic::ExpandoClass>,
            pub _dataArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _version: i32,
        }
        methods {
            static fn GetAlignedSize(len: i32) -> i32;
            ctor fn New_0();
            ctor fn New_ExpandoClass_Il2CppArray_i32_1(klass: __il::Gc<crate::System::Dynamic::ExpandoClass>, data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, version: i32);
            inst fn UpdateClass(newClass: __il::Gc<crate::System::Dynamic::ExpandoClass>) -> __il::Gc<crate::System::Dynamic::ExpandoObject_ExpandoData>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ExpandoClass_Il2CppArray_i32_1(klass: __il::Gc<crate::System::Dynamic::ExpandoClass>, data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, version: i32) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Length() -> i32;
            inst fn get_Version() -> i32;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject+KeyCollection")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject/KeyCollection", feature = "System+Dynamic+ExpandoObject+KeyCollection")]
    class ExpandoObject_KeyCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _expando: __il::Gc<crate::System::Dynamic::ExpandoObject>,
            pub _expandoVersion: i32,
            pub _expandoCount: i32,
            pub _expandoData: __il::Gc<crate::System::Dynamic::ExpandoObject_ExpandoData>,
        }
        methods {
            inst fn Add(item: __il::Gc<__il::Il2CppString>);
            inst fn CheckVersion();
            inst fn Clear();
            inst fn Contains(item: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>);
            inst fn Remove(item: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject+KeyCollectionDebugView")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject/KeyCollectionDebugView", feature = "System+Dynamic+ExpandoObject+KeyCollectionDebugView")]
    class ExpandoObject_KeyCollectionDebugView: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject+MetaExpando")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject/MetaExpando", feature = "System+Dynamic+ExpandoObject+MetaExpando")]
    class ExpandoObject_MetaExpando: crate::System::Dynamic::DynamicMetaObject {
        methods {
            inst fn AddDynamicTestAndDefer(binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>, klass: __il::Gc<crate::System::Dynamic::ExpandoClass>, originalClass: __il::Gc<crate::System::Dynamic::ExpandoClass>, succeeds: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(7) fn BindDeleteMember(binder: __il::Gc<crate::System::Dynamic::DeleteMemberBinder>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(5) fn BindGetMember(binder: __il::Gc<crate::System::Dynamic::GetMemberBinder>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn BindGetOrInvokeMember(binder: __il::Gc<crate::System::Dynamic::DynamicMetaObjectBinder>, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool, fallback: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, fallbackInvoke: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Dynamic::DynamicMetaObject>, __il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(11) fn BindInvokeMember(binder: __il::Gc<crate::System::Dynamic::InvokeMemberBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            virtual(6) fn BindSetMember(binder: __il::Gc<crate::System::Dynamic::SetMemberBinder>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn GetClassEnsureIndex(name: __il::Gc<__il::Il2CppString>, caseInsensitive: bool, obj: __il::Gc<crate::System::Dynamic::ExpandoObject>, klass: __il::ByRefMut<__il::Gc<crate::System::Dynamic::ExpandoClass>>, index: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Dynamic::ExpandoClass>;
            virtual(16) fn GetDynamicMemberNames() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetLimitedSelf() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn GetRestrictions() -> __il::Gc<crate::System::Dynamic::BindingRestrictions>;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, value: __il::Gc<crate::System::Dynamic::ExpandoObject>);
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, value: __il::Gc<crate::System::Dynamic::ExpandoObject>) = ".ctor";
            inst fn get_Value() -> __il::Gc<crate::System::Dynamic::ExpandoObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject+ValueCollection")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject/ValueCollection", feature = "System+Dynamic+ExpandoObject+ValueCollection")]
    class ExpandoObject_ValueCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<__il::Il2CppObject>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _expando: __il::Gc<crate::System::Dynamic::ExpandoObject>,
            pub _expandoVersion: i32,
            pub _expandoCount: i32,
            pub _expandoData: __il::Gc<crate::System::Dynamic::ExpandoObject_ExpandoData>,
        }
        methods {
            inst fn Add(item: __il::Gc<__il::Il2CppObject>);
            inst fn CheckVersion();
            inst fn Clear();
            inst fn Contains(item: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>);
            inst fn Remove(item: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(expando: __il::Gc<crate::System::Dynamic::ExpandoObject>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Dynamic+ExpandoObject+ValueCollectionDebugView")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ExpandoObject/ValueCollectionDebugView", feature = "System+Dynamic+ExpandoObject+ValueCollectionDebugView")]
    class ExpandoObject_ValueCollectionDebugView: __il::Il2CppObject {}
}
