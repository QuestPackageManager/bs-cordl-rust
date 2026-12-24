use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer", feature = "LiteNetLib+Utils+NetSerializer")]
    class NetSerializer: __il::Il2CppObject {
        fields {
            pub _writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _maxStringLength: i32,
            pub _registeredTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::LiteNetLib::Utils::NetSerializer_CustomType>>>,
        }
        types {
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+BoolSerializer_1")]
            pub BoolSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_BoolSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+ByteSerializer_1")]
            pub ByteSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_ByteSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+CharSerializer_1")]
            pub CharSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_CharSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+ClassInfo_1")]
            pub ClassInfo_1<T> = crate::LiteNetLib::Utils::NetSerializer_ClassInfo_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+CustomType")]
            pub CustomType = crate::LiteNetLib::Utils::NetSerializer_CustomType;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+CustomTypeClass_1")]
            pub CustomTypeClass_1<TProperty> = crate::LiteNetLib::Utils::NetSerializer_CustomTypeClass_1<TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+CustomTypeStatic_1")]
            pub CustomTypeStatic_1<TProperty> = crate::LiteNetLib::Utils::NetSerializer_CustomTypeStatic_1<TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+CustomTypeStruct_1")]
            pub CustomTypeStruct_1<TProperty> = crate::LiteNetLib::Utils::NetSerializer_CustomTypeStruct_1<TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+DoubleSerializer_1")]
            pub DoubleSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_DoubleSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+EnumByteSerializer_1")]
            pub EnumByteSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_EnumByteSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+EnumIntSerializer_1")]
            pub EnumIntSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_EnumIntSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FastCallClass_2")]
            pub FastCallClass_2<TClass, TProperty> = crate::LiteNetLib::Utils::NetSerializer_FastCallClass_2<TClass, TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FastCallSpecificAuto_2")]
            pub FastCallSpecificAuto_2<TClass, TProperty> = crate::LiteNetLib::Utils::NetSerializer_FastCallSpecificAuto_2<TClass, TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FastCallSpecific_2")]
            pub FastCallSpecific_2<TClass, TProperty> = crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<TClass, TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FastCallStatic_2")]
            pub FastCallStatic_2<TClass, TProperty> = crate::LiteNetLib::Utils::NetSerializer_FastCallStatic_2<TClass, TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FastCallStruct_2")]
            pub FastCallStruct_2<TClass, TProperty> = crate::LiteNetLib::Utils::NetSerializer_FastCallStruct_2<TClass, TProperty>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FastCall_1")]
            pub FastCall_1<T> = crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+FloatSerializer_1")]
            pub FloatSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_FloatSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+IPEndPointSerializer_1")]
            pub IPEndPointSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_IPEndPointSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+IntSerializer_1")]
            pub IntSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_IntSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+LongSerializer_1")]
            pub LongSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_LongSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+SByteSerializer_1")]
            pub SByteSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_SByteSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+ShortSerializer_1")]
            pub ShortSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_ShortSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+StringSerializer_1")]
            pub StringSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_StringSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+UIntSerializer_1")]
            pub UIntSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_UIntSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+ULongSerializer_1")]
            pub ULongSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_ULongSerializer_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetSerializer+UShortSerializer_1")]
            pub UShortSerializer_1<T> = crate::LiteNetLib::Utils::NetSerializer_UShortSerializer_1<T>;
        }
        methods {
            inst fn Deserialize_NetDataReader0<T>(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> T = "Deserialize";
            inst fn Deserialize_T1<T>(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, target: T) -> bool = "Deserialize";
            ctor fn New_0();
            ctor fn New_i32_1(maxStringLength: i32);
            inst fn Register<T>();
            inst fn RegisterInternal<T>() -> __il::Gc<crate::LiteNetLib::Utils::NetSerializer_ClassInfo_1<T>>;
            inst fn RegisterNestedType_0<T>() = "RegisterNestedType";
            inst fn RegisterNestedType_Action_2_Func_2_2<T>(writer: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, T>>, reader: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, T>>) = "RegisterNestedType";
            inst fn RegisterNestedType_Func_1_1<T>(constructor: __il::Gc<crate::System::Func_1<T>>) = "RegisterNestedType";
            inst fn Serialize_NetDataWriter_T0<T>(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, obj: T) = "Serialize";
            inst fn Serialize_T1<T>(obj: T) -> __il::Gc<__il::Il2CppArray<u8>> = "Serialize";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(maxStringLength: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+BoolSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/BoolSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+BoolSerializer_1")]
    class NetSerializer_BoolSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, bool> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+ByteSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/ByteSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+ByteSerializer_1")]
    class NetSerializer_ByteSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, u8> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+CharSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/CharSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+CharSerializer_1")]
    class NetSerializer_CharSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecificAuto_2<T, __il::Il2CppChar> {
        methods {
            virtual(9) fn ElementRead(r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, prop: __il::ByRefMut<__il::Il2CppChar>);
            virtual(10) fn ElementWrite(w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, prop: __il::ByRefMut<__il::Il2CppChar>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+ClassInfo_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/ClassInfo`1", feature = "LiteNetLib+Utils+NetSerializer+ClassInfo_1")]
    class NetSerializer_ClassInfo_1<T>: __il::Il2CppObject {
        fields {
            pub _serializers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>>>,
            pub _membersCount: i32,
        }
        methods {
            ctor fn New(serializers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>>>);
            inst fn Read(obj: T, reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Write(obj: T, writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(serializers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+CustomType")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/CustomType", feature = "LiteNetLib+Utils+NetSerializer+CustomType")]
    class NetSerializer_CustomType: __il::Il2CppObject, contract = NetSerializer_CustomType_Methods {
        methods {
            abstract(4) fn Get<T>() -> __il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+CustomTypeClass_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/CustomTypeClass`1", feature = "LiteNetLib+Utils+NetSerializer+CustomTypeClass_1")]
    class NetSerializer_CustomTypeClass_1<TProperty>: crate::LiteNetLib::Utils::NetSerializer_CustomType {
        fields {
            pub _constructor: __il::Gc<crate::System::Func_1<TProperty>>,
        }
        methods {
            virtual(4) fn Get<T>() -> __il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>;
            ctor fn New(constructor: __il::Gc<crate::System::Func_1<TProperty>>);
            inst fn _ctor(constructor: __il::Gc<crate::System::Func_1<TProperty>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+CustomTypeStatic_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/CustomTypeStatic`1", feature = "LiteNetLib+Utils+NetSerializer+CustomTypeStatic_1")]
    class NetSerializer_CustomTypeStatic_1<TProperty>: crate::LiteNetLib::Utils::NetSerializer_CustomType {
        fields {
            pub _writer: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, TProperty>>,
            pub _reader: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, TProperty>>,
        }
        methods {
            virtual(4) fn Get<T>() -> __il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>;
            ctor fn New(writer: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, TProperty>>, reader: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, TProperty>>);
            inst fn _ctor(writer: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, TProperty>>, reader: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, TProperty>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+CustomTypeStruct_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/CustomTypeStruct`1", feature = "LiteNetLib+Utils+NetSerializer+CustomTypeStruct_1")]
    class NetSerializer_CustomTypeStruct_1<TProperty>: crate::LiteNetLib::Utils::NetSerializer_CustomType {
        methods {
            virtual(4) fn Get<T>() -> __il::Gc<crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+DoubleSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/DoubleSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+DoubleSerializer_1")]
    class NetSerializer_DoubleSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, f64> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+EnumByteSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/EnumByteSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+EnumByteSerializer_1")]
    class NetSerializer_EnumByteSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCall_1<T> {
        fields {
            pub Property: __il::Gc<crate::System::Reflection::PropertyInfo>,
            pub PropertyType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(property: __il::Gc<crate::System::Reflection::PropertyInfo>, propertyType: __il::Gc<crate::System::Type>);
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(property: __il::Gc<crate::System::Reflection::PropertyInfo>, propertyType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+EnumIntSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/EnumIntSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+EnumIntSerializer_1")]
    class NetSerializer_EnumIntSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_EnumByteSerializer_1<T> {
        methods {
            ctor fn New(property: __il::Gc<crate::System::Reflection::PropertyInfo>, propertyType: __il::Gc<crate::System::Type>);
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(property: __il::Gc<crate::System::Reflection::PropertyInfo>, propertyType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FastCallClass_2")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FastCallClass`2", feature = "LiteNetLib+Utils+NetSerializer+FastCallClass_2")]
    class NetSerializer_FastCallClass_2<TClass, TProperty>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<TClass, TProperty> {
        fields {
            pub _constructor: __il::Gc<crate::System::Func_1<TProperty>>,
        }
        methods {
            ctor fn New(constructor: __il::Gc<crate::System::Func_1<TProperty>>);
            virtual(5) fn Read(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(constructor: __il::Gc<crate::System::Func_1<TProperty>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FastCallSpecificAuto_2")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FastCallSpecificAuto`2", feature = "LiteNetLib+Utils+NetSerializer+FastCallSpecificAuto_2")]
    class NetSerializer_FastCallSpecificAuto_2<TClass, TProperty>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<TClass, TProperty>, contract = NetSerializer_FastCallSpecificAuto_2_Methods {
        methods {
            abstract(9) fn ElementRead(r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, prop: __il::ByRefMut<TProperty>);
            abstract(10) fn ElementWrite(w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, prop: __il::ByRefMut<TProperty>);
            ctor fn New();
            virtual(5) fn Read(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FastCallSpecific_2")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FastCallSpecific`2", feature = "LiteNetLib+Utils+NetSerializer+FastCallSpecific_2")]
    class NetSerializer_FastCallSpecific_2<TClass, TProperty>: crate::LiteNetLib::Utils::NetSerializer_FastCall_1<TClass>, contract = NetSerializer_FastCallSpecific_2_Methods {
        fields {
            pub Getter: __il::Gc<crate::System::Func_2<TClass, TProperty>>,
            pub Setter: __il::Gc<crate::System::Action_2<TClass, TProperty>>,
            pub GetterArr: __il::Gc<crate::System::Func_2<TClass, __il::Gc<__il::Il2CppArray<TProperty>>>>,
            pub SetterArr: __il::Gc<crate::System::Action_2<TClass, __il::Gc<__il::Il2CppArray<TProperty>>>>,
        }
        methods {
            virtual(4) fn Init(getMethod: __il::Gc<crate::System::Reflection::MethodInfo>, setMethod: __il::Gc<crate::System::Reflection::MethodInfo>, isArray: bool);
            ctor fn New();
            inst fn ReadArrayHelper(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<__il::Il2CppArray<TProperty>>;
            inst fn WriteArrayHelper(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) -> __il::Gc<__il::Il2CppArray<TProperty>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FastCallStatic_2")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FastCallStatic`2", feature = "LiteNetLib+Utils+NetSerializer+FastCallStatic_2")]
    class NetSerializer_FastCallStatic_2<TClass, TProperty>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<TClass, TProperty> {
        fields {
            pub _writer: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, TProperty>>,
            pub _reader: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, TProperty>>,
        }
        methods {
            ctor fn New(write: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, TProperty>>, read: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, TProperty>>);
            virtual(5) fn Read(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(write: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, TProperty>>, read: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, TProperty>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FastCallStruct_2")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FastCallStruct`2", feature = "LiteNetLib+Utils+NetSerializer+FastCallStruct_2")]
    class NetSerializer_FastCallStruct_2<TClass, TProperty>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<TClass, TProperty> {
        fields {
            pub _p: TProperty,
        }
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: TClass, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: TClass, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FastCall_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FastCall`1", feature = "LiteNetLib+Utils+NetSerializer+FastCall_1")]
    class NetSerializer_FastCall_1<T>: __il::Il2CppObject, contract = NetSerializer_FastCall_1_Methods {
        fields {
            pub IsArray: bool,
        }
        methods {
            virtual(4) fn Init(getMethod: __il::Gc<crate::System::Reflection::MethodInfo>, setMethod: __il::Gc<crate::System::Reflection::MethodInfo>, isArray: bool);
            ctor fn New();
            abstract(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            abstract(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+FloatSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/FloatSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+FloatSerializer_1")]
    class NetSerializer_FloatSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, f32> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+IPEndPointSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/IPEndPointSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+IPEndPointSerializer_1")]
    class NetSerializer_IPEndPointSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecificAuto_2<T, __il::Gc<crate::System::Net::IPEndPoint>> {
        methods {
            virtual(9) fn ElementRead(r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, prop: __il::ByRefMut<__il::Gc<crate::System::Net::IPEndPoint>>);
            virtual(10) fn ElementWrite(w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, prop: __il::ByRefMut<__il::Gc<crate::System::Net::IPEndPoint>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+IntSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/IntSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+IntSerializer_1")]
    class NetSerializer_IntSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, i32> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+LongSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/LongSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+LongSerializer_1")]
    class NetSerializer_LongSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, i64> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+SByteSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/SByteSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+SByteSerializer_1")]
    class NetSerializer_SByteSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, i8> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+ShortSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/ShortSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+ShortSerializer_1")]
    class NetSerializer_ShortSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, i16> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+StringSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/StringSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+StringSerializer_1")]
    class NetSerializer_StringSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, __il::Gc<__il::Il2CppString>> {
        fields {
            pub _maxLength: i32,
        }
        methods {
            ctor fn New(maxLength: i32);
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor(maxLength: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+UIntSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/UIntSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+UIntSerializer_1")]
    class NetSerializer_UIntSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, u32> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+ULongSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/ULongSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+ULongSerializer_1")]
    class NetSerializer_ULongSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, u64> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetSerializer+UShortSerializer_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetSerializer/UShortSerializer`1", feature = "LiteNetLib+Utils+NetSerializer+UShortSerializer_1")]
    class NetSerializer_UShortSerializer_1<T>: crate::LiteNetLib::Utils::NetSerializer_FastCallSpecific_2<T, u16> {
        methods {
            ctor fn New();
            virtual(5) fn Read(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(7) fn ReadArray(inf: T, r: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            virtual(6) fn Write(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            virtual(8) fn WriteArray(inf: T, w: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
