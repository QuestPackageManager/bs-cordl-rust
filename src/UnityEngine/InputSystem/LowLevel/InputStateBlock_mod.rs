use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateBlock")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateBlock", feature = "UnityEngine+InputSystem+LowLevel+InputStateBlock")]
    struct InputStateBlock {
        fields {
            pub _format_k__BackingField: crate::UnityEngine::InputSystem::Utilities::FourCC,
            pub m_ByteOffset: u32,
            pub _bitOffset_k__BackingField: u32,
            pub _sizeInBits_k__BackingField: u32,
        }
        consts {
            AutomaticOffset: u32 = 4294967294u32;
            InvalidOffset: u32 = 4294967295u32;
            kFormatBit: i32 = 1112101920i32;
            kFormatByte: i32 = 1113150533i32;
            kFormatDouble: i32 = 1145195552i32;
            kFormatFloat: i32 = 1179407392i32;
            kFormatInt: i32 = 1229870112i32;
            kFormatInvalid: i32 = 0i32;
            kFormatLong: i32 = 1280198432i32;
            kFormatPose: i32 = 1349481317i32;
            kFormatQuaternion: i32 = 1364541780i32;
            kFormatSBit: i32 = 1396853076i32;
            kFormatSByte: i32 = 1396857172i32;
            kFormatShort: i32 = 1397248596i32;
            kFormatUInt: i32 = 1430867540i32;
            kFormatULong: i32 = 1431064135i32;
            kFormatUShort: i32 = 1431521364i32;
            kFormatVector2: i32 = 1447379762i32;
            kFormatVector3: i32 = 1447379763i32;
        }
        methods {
            inst fn CopyToFrom(toStatePtr: __il::Gc<__il::Il2CppObject>, fromStatePtr: __il::Gc<__il::Il2CppObject>);
            inst fn FloatToPrimitiveValue(value: f32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn GetPrimitiveFormatFromType(_cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn GetSizeOfPrimitiveFormatInBits(_cordl_type: crate::UnityEngine::InputSystem::Utilities::FourCC) -> i32;
            inst fn ReadDouble(statePtr: __il::Gc<__il::Il2CppObject>) -> f64;
            inst fn ReadFloat(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn ReadInt(statePtr: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Write(statePtr: __il::Gc<__il::Il2CppObject>, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue);
            inst fn WriteDouble(statePtr: __il::Gc<__il::Il2CppObject>, value: f64);
            inst fn WriteFloat(statePtr: __il::Gc<__il::Il2CppObject>, value: f32);
            inst fn WriteInt(statePtr: __il::Gc<__il::Il2CppObject>, value: i32);
            inst fn get_alignedSizeInBytes() -> u32;
            inst fn get_bitOffset() -> u32;
            inst fn get_byteOffset() -> u32;
            inst fn get_effectiveBitOffset() -> u32;
            inst fn get_effectiveByteOffset() -> u32;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_sizeInBits() -> u32;
            inst fn set_bitOffset(value: u32);
            inst fn set_byteOffset(value: u32);
            inst fn set_format(value: crate::UnityEngine::InputSystem::Utilities::FourCC);
            inst fn set_sizeInBits(value: u32);
        }
    }
}
