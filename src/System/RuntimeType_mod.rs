use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+RuntimeType")]
cordl_type! {
    #[il2cpp("System", "RuntimeType", feature = "System+RuntimeType")]
    class RuntimeType: crate::System::Reflection::TypeInfo {
        implements {
            crate::System::ICloneable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub type_info: __il::Gc<crate::System::MonoTypeInfo>,
            pub GenericCache: __il::Gc<__il::Il2CppObject>,
            pub m_serializationCtor: __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>,
        }
        consts {
            BinderGetSetField: i32 = 3072i32;
            BinderGetSetProperty: i32 = 12288i32;
            BinderNonCreateInstance: i32 = 15616i32;
            BinderNonFieldGetSet: i32 = 16773888i32;
            BinderSetInvokeField: i32 = 2304i32;
            BinderSetInvokeProperty: i32 = 8448i32;
            ClassicBindingMask: i32 = 61696i32;
            GenericParameterCountAny: i32 = -1i32;
            InvocationMask: i32 = 65280i32;
            MemberBindingMask: i32 = 255i32;
        }
        types {
            #[cfg(feature = "System+RuntimeType+ListBuilder_1")]
            pub ListBuilder_1<T> = crate::System::RuntimeType_ListBuilder_1<T>;
            #[cfg(feature = "System+RuntimeType+MemberListType")]
            pub MemberListType = crate::System::RuntimeType_MemberListType;
        }
        methods {
            inst fn CheckValue(value: __il::Gc<__il::Il2CppObject>, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, invokeAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppObject>;
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateInstanceCheckThis();
            inst fn CreateInstanceDefaultCtor(publicOnly: bool, skipCheckThis: bool, fillCache: bool, wrapExceptions: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateInstanceForAnotherGenericParameter(genericType: __il::Gc<crate::System::Type>, genericArgument: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateInstanceImpl(bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateInstanceInternal(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateInstanceMono(nonPublic: bool, wrapExceptions: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateInstanceSlow(publicOnly: bool, wrapExceptions: bool, skipCheckThis: bool, fillCache: bool) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn FilterApplyBase(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, bindingFlags: crate::System::Reflection::BindingFlags, isPublic: bool, isNonProtectedInternal: bool, isStatic: bool, name: __il::Gc<__il::Il2CppString>, prefixLookup: bool) -> bool;
            static fn FilterApplyConstructorInfo(constructor: __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>, bindingFlags: crate::System::Reflection::BindingFlags, callConv: crate::System::Reflection::CallingConventions, argumentTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
            static fn FilterApplyMethodBase(methodBase: __il::Gc<crate::System::Reflection::MethodBase>, methodFlags: crate::System::Reflection::BindingFlags, bindingFlags: crate::System::Reflection::BindingFlags, callConv: crate::System::Reflection::CallingConventions, argumentTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
            static fn FilterApplyMethodInfo(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>, bindingFlags: crate::System::Reflection::BindingFlags, callConv: crate::System::Reflection::CallingConventions, argumentTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
            static fn FilterApplyPrefixLookup(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> bool;
            static fn FilterApplyType(_cordl_type: __il::Gc<crate::System::Type>, bindingFlags: crate::System::Reflection::BindingFlags, name: __il::Gc<__il::Il2CppString>, prefixLookup: bool, ns: __il::Gc<__il::Il2CppString>) -> bool;
            static fn FilterHelper_ByRefMut1(bindingFlags: crate::System::Reflection::BindingFlags, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ignoreCase: __il::ByRefMut<bool>, listType: __il::ByRefMut<crate::System::RuntimeType_MemberListType>) = "FilterHelper";
            static fn FilterHelper__cordl_bool_ByRefMut_ByRefMut0(bindingFlags: crate::System::Reflection::BindingFlags, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, allowPrefixLookup: bool, prefixLookup: __il::ByRefMut<bool>, ignoreCase: __il::ByRefMut<bool>, listType: __il::ByRefMut<crate::System::RuntimeType_MemberListType>) = "FilterHelper";
            static fn FilterPreCalculate(isPublic: bool, isInherited: bool, isStatic: bool) -> crate::System::Reflection::BindingFlags;
            virtual(134) fn FormatTypeName(serialization: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(47) fn GetArrayRank() -> i32;
            virtual(55) fn GetAttributeFlagsImpl() -> crate::System::Reflection::TypeAttributes;
            inst fn GetBaseType() -> __il::Gc<crate::System::RuntimeType>;
            inst fn GetCachedName(kind: crate::System::TypeNameKind) -> __il::Gc<__il::Il2CppString>;
            inst fn GetConstructorCandidates(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, callConv: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Reflection::ConstructorInfo>>;
            virtual(81) fn GetConstructorImpl(bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, callConvention: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            virtual(83) fn GetConstructors(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ConstructorInfo>>>;
            inst fn GetConstructors_internal(bindingAttr: crate::System::Reflection::BindingFlags, reflectedType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::RuntimeConstructorInfo>>>;
            inst fn GetConstructors_native(bindingAttr: crate::System::Reflection::BindingFlags) -> crate::System::IntPtr;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetDefaultConstructor() -> __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>;
            inst fn GetDefaultMemberName() -> __il::Gc<__il::Il2CppString>;
            virtual(46) fn GetElementType() -> __il::Gc<crate::System::Type>;
            virtual(17) fn GetEnumName(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn GetEnumNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(125) fn GetEnumUnderlyingType() -> __il::Gc<crate::System::Type>;
            virtual(126) fn GetEnumValues() -> __il::Gc<crate::System::Array>;
            virtual(85) fn GetEvent(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Reflection::EventInfo>;
            inst fn GetEventCandidates(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Reflection::EventInfo>>;
            virtual(86) fn GetEvents(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::EventInfo>>>;
            inst fn GetEvents_internal(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType, reflectedType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::RuntimeEventInfo>>>;
            inst fn GetEvents_native(name: crate::System::IntPtr, listType: crate::System::RuntimeType_MemberListType) -> crate::System::IntPtr;
            virtual(88) fn GetField(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Reflection::FieldInfo>;
            inst fn GetFieldCandidates(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Reflection::FieldInfo>>;
            virtual(90) fn GetFields(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>;
            inst fn GetFields_internal(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType, reflectedType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::RuntimeFieldInfo>>>;
            inst fn GetFields_native(name: crate::System::IntPtr, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType) -> crate::System::IntPtr;
            static fn GetGUID(_cordl_type: __il::Gc<crate::System::Type>, guid: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(50) fn GetGenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn GetGenericArgumentsInternal_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::RuntimeType>>> = "GetGenericArgumentsInternal";
            inst fn GetGenericArgumentsInternal__cordl_bool1(runtimeArray: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>> = "GetGenericArgumentsInternal";
            inst fn GetGenericParameterAttributes() -> crate::System::Reflection::GenericParameterAttributes;
            virtual(53) fn GetGenericParameterConstraints() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn GetGenericParameterPosition() -> i32;
            virtual(48) fn GetGenericTypeDefinition() -> __il::Gc<crate::System::Type>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(120) fn GetInterface(fullname: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::Type>;
            virtual(122) fn GetInterfaceMap(ifaceType: __il::Gc<crate::System::Type>) -> crate::System::Reflection::InterfaceMapping;
            static fn GetInterfaceMapData(t: __il::Gc<crate::System::Type>, iface: __il::Gc<crate::System::Type>, targets: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>>, methods: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>>);
            virtual(121) fn GetInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            virtual(93) fn GetMember(name: __il::Gc<__il::Il2CppString>, _cordl_type: crate::System::Reflection::MemberTypes, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            virtual(94) fn GetMembers(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            inst fn GetMethodCandidates_BindingFlags_CallingConventions_Il2CppArray_i32_0(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, callConv: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, genericParamCount: i32, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Reflection::MethodInfo>> = "GetMethodCandidates";
            inst fn GetMethodCandidates_i32_BindingFlags_CallingConventions_Il2CppArray1(name: __il::Gc<__il::Il2CppString>, genericParameterCount: i32, bindingAttr: crate::System::Reflection::BindingFlags, callConv: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Reflection::MethodInfo>> = "GetMethodCandidates";
            virtual(101) fn GetMethodImpl(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, callConv: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn GetMethodImplCommon(name: __il::Gc<__il::Il2CppString>, genericParameterCount: i32, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, callConv: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(103) fn GetMethods(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>;
            inst fn GetMethodsByName(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType, reflectedType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::RuntimeMethodInfo>>>;
            inst fn GetMethodsByName_native(namePtr: crate::System::IntPtr, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType) -> crate::System::IntPtr;
            virtual(104) fn GetNestedType(fullname: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Type>;
            inst fn GetNestedTypeCandidates(fullname: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Type>>;
            inst fn GetNestedTypes_internal(displayName: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::RuntimeType>>>;
            inst fn GetNestedTypes_native(name: crate::System::IntPtr, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType) -> crate::System::IntPtr;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(113) fn GetProperties(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>;
            inst fn GetPropertiesByName(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType, reflectedType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::RuntimePropertyInfo>>>;
            inst fn GetPropertiesByName_native(name: crate::System::IntPtr, bindingAttr: crate::System::Reflection::BindingFlags, listType: crate::System::RuntimeType_MemberListType) -> crate::System::IntPtr;
            inst fn GetPropertyCandidates(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, allowPrefixLookup: bool) -> crate::System::RuntimeType_ListBuilder_1<__il::Gc<crate::System::Reflection::PropertyInfo>>;
            virtual(111) fn GetPropertyImpl(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, returnType: __il::Gc<crate::System::Type>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            inst fn GetRuntimeAssembly() -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            inst fn GetRuntimeModule() -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            inst fn GetSerializationCtor() -> __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>;
            static fn GetType(typeName: __il::Gc<__il::Il2CppString>, throwOnError: bool, ignoreCase: bool, reflectionOnly: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::RuntimeType>;
            virtual(115) fn GetTypeCodeImpl() -> crate::System::TypeCode;
            static fn GetTypeCodeImplInternal(_cordl_type: __il::Gc<crate::System::Type>) -> crate::System::TypeCode;
            static fn GetTypeFromCLSIDImpl(clsid: crate::System::Guid, server: __il::Gc<__il::Il2CppString>, throwOnError: bool) -> __il::Gc<crate::System::Type>;
            virtual(45) fn HasElementTypeImpl() -> bool;
            virtual(118) fn InvokeMember(name: __il::Gc<__il::Il2CppString>, bindingFlags: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, target: __il::Gc<__il::Il2CppObject>, providedArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, namedParams: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(32) fn IsArrayImpl() -> bool;
            virtual(22) fn IsAssignableFrom(c: __il::Gc<crate::System::Type>) -> bool;
            virtual(34) fn IsByRefImpl() -> bool;
            virtual(66) fn IsCOMObjectImpl() -> bool;
            virtual(68) fn IsContextfulImpl() -> bool;
            static fn IsConvertibleToPrimitiveType(value: __il::Gc<__il::Il2CppObject>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(16) fn IsEnumDefined(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(124) fn IsEquivalentTo(other: __il::Gc<crate::System::Type>) -> bool;
            inst fn IsGenericCOMObjectImpl() -> bool;
            virtual(123) fn IsInstanceOfType(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(36) fn IsPointerImpl() -> bool;
            virtual(74) fn IsPrimitiveImpl() -> bool;
            virtual(21) fn IsSubclassOf(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            virtual(76) fn IsValueTypeImpl() -> bool;
            virtual(127) fn MakeArrayType_0() -> __il::Gc<crate::System::Type> = "MakeArrayType";
            virtual(128) fn MakeArrayType_i32_1(rank: i32) -> __il::Gc<crate::System::Type> = "MakeArrayType";
            virtual(129) fn MakeByRefType() -> __il::Gc<crate::System::Type>;
            virtual(130) fn MakeGenericType_Il2CppArray0(instantiation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Type> = "MakeGenericType";
            static fn MakeGenericType_Type_Il2CppArray1(gt: __il::Gc<crate::System::Type>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Type> = "MakeGenericType";
            virtual(131) fn MakePointerType_1() -> __il::Gc<crate::System::Type> = "MakePointerType";
            static fn MakePointerType_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type> = "MakePointerType";
            ctor fn New();
            static fn SanityCheckGenericArguments(genericArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::RuntimeType>>>, genericParamters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::RuntimeType>>>);
            static fn SplitName(fullname: __il::Gc<__il::Il2CppString>, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn ThrowIfTypeNeverValidGenericArgument(_cordl_type: __il::Gc<crate::System::RuntimeType>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryConvertToType(value: __il::Gc<__il::Il2CppObject>, failed: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            inst fn getFullName(full_name: bool, assembly_qualified: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(27) fn get_Assembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(25) fn get_AssemblyQualifiedName() -> __il::Gc<__il::Il2CppString>;
            virtual(117) fn get_BaseType() -> __il::Gc<crate::System::Type>;
            virtual(20) fn get_ContainsGenericParameters() -> bool;
            virtual(29) fn get_DeclaringMethod() -> __il::Gc<crate::System::Reflection::MethodBase>;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(26) fn get_FullName() -> __il::Gc<__il::Il2CppString>;
            virtual(116) fn get_GUID() -> crate::System::Guid;
            virtual(52) fn get_GenericParameterAttributes() -> crate::System::Reflection::GenericParameterAttributes;
            virtual(51) fn get_GenericParameterPosition() -> i32;
            virtual(37) fn get_IsConstructedGenericType() -> bool;
            virtual(70) fn get_IsEnum() -> bool;
            virtual(38) fn get_IsGenericParameter() -> bool;
            virtual(40) fn get_IsGenericType() -> bool;
            virtual(41) fn get_IsGenericTypeDefinition() -> bool;
            virtual(42) fn get_IsSZArray() -> bool;
            virtual(133) fn get_IsSzArray() -> bool;
            virtual(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(28) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            virtual(114) fn get_TypeHandle() -> crate::System::RuntimeTypeHandle;
            virtual(30) fn get_UnderlyingSystemType() -> __il::Gc<crate::System::Type>;
            inst fn make_array_type(rank: i32) -> __il::Gc<crate::System::Type>;
            inst fn make_byref_type() -> __il::Gc<crate::System::Type>;
            static fn op_Equality(left: __il::Gc<crate::System::RuntimeType>, right: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::RuntimeType>, right: __il::Gc<crate::System::RuntimeType>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+RuntimeType+ListBuilder_1")]
cordl_type! {
    #[il2cpp("System", "RuntimeType/ListBuilder`1", feature = "System+RuntimeType+ListBuilder_1")]
    struct RuntimeType_ListBuilder_1<T> {
        fields {
            pub _items: __il::Gc<__il::Il2CppArray<T>>,
            pub _item: T,
            pub _count: i32,
            pub _capacity: i32,
        }
        methods {
            inst fn Add(item: T);
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, index: i32);
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
        }
    }
}
#[cfg(feature = "cordl_class_System+RuntimeType+MemberListType")]
cordl_type! {
    #[il2cpp("System", "RuntimeType/MemberListType")]
    enum RuntimeType_MemberListType: i32 {
        All = 0i32,
        CaseSensitive = 1i32,
        CaseInsensitive = 2i32,
        HandleToInfo = 3i32,
    }
}
