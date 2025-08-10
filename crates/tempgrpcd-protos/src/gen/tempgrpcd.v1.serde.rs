// @generated
impl serde::Serialize for AmbientCondition {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.temperature != 0. {
            len += 1;
        }
        if self.humidity != 0. {
            len += 1;
        }
        if self.illumination != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("tempgrpcd.v1.AmbientCondition", len)?;
        if self.temperature != 0. {
            struct_ser.serialize_field("temperature", &self.temperature)?;
        }
        if self.humidity != 0. {
            struct_ser.serialize_field("humidity", &self.humidity)?;
        }
        if self.illumination != 0. {
            struct_ser.serialize_field("illumination", &self.illumination)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AmbientCondition {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "temperature",
            "humidity",
            "illumination",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Temperature,
            Humidity,
            Illumination,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "temperature" => Ok(GeneratedField::Temperature),
                            "humidity" => Ok(GeneratedField::Humidity),
                            "illumination" => Ok(GeneratedField::Illumination),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AmbientCondition;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct tempgrpcd.v1.AmbientCondition")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AmbientCondition, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut temperature__ = None;
                let mut humidity__ = None;
                let mut illumination__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Temperature => {
                            if temperature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("temperature"));
                            }
                            temperature__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Humidity => {
                            if humidity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("humidity"));
                            }
                            humidity__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Illumination => {
                            if illumination__.is_some() {
                                return Err(serde::de::Error::duplicate_field("illumination"));
                            }
                            illumination__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(AmbientCondition {
                    temperature: temperature__.unwrap_or_default(),
                    humidity: humidity__.unwrap_or_default(),
                    illumination: illumination__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("tempgrpcd.v1.AmbientCondition", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetAmbientConditionsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.start_time.is_some() {
            len += 1;
        }
        if self.end_time.is_some() {
            len += 1;
        }
        if self.samples.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("tempgrpcd.v1.GetAmbientConditionsRequest", len)?;
        if let Some(v) = self.start_time.as_ref() {
            struct_ser.serialize_field("startTime", v)?;
        }
        if let Some(v) = self.end_time.as_ref() {
            struct_ser.serialize_field("endTime", v)?;
        }
        if let Some(v) = self.samples.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("samples", ToString::to_string(&v).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetAmbientConditionsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "start_time",
            "startTime",
            "end_time",
            "endTime",
            "samples",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            StartTime,
            EndTime,
            Samples,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "startTime" | "start_time" => Ok(GeneratedField::StartTime),
                            "endTime" | "end_time" => Ok(GeneratedField::EndTime),
                            "samples" => Ok(GeneratedField::Samples),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetAmbientConditionsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct tempgrpcd.v1.GetAmbientConditionsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetAmbientConditionsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut start_time__ = None;
                let mut end_time__ = None;
                let mut samples__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::StartTime => {
                            if start_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startTime"));
                            }
                            start_time__ = map_.next_value()?;
                        }
                        GeneratedField::EndTime => {
                            if end_time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endTime"));
                            }
                            end_time__ = map_.next_value()?;
                        }
                        GeneratedField::Samples => {
                            if samples__.is_some() {
                                return Err(serde::de::Error::duplicate_field("samples"));
                            }
                            samples__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                    }
                }
                Ok(GetAmbientConditionsRequest {
                    start_time: start_time__,
                    end_time: end_time__,
                    samples: samples__,
                })
            }
        }
        deserializer.deserialize_struct("tempgrpcd.v1.GetAmbientConditionsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetAmbientConditionsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.ambient_conditions.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("tempgrpcd.v1.GetAmbientConditionsResponse", len)?;
        if !self.ambient_conditions.is_empty() {
            struct_ser.serialize_field("ambientConditions", &self.ambient_conditions)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetAmbientConditionsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ambient_conditions",
            "ambientConditions",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AmbientConditions,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ambientConditions" | "ambient_conditions" => Ok(GeneratedField::AmbientConditions),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetAmbientConditionsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct tempgrpcd.v1.GetAmbientConditionsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetAmbientConditionsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ambient_conditions__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AmbientConditions => {
                            if ambient_conditions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ambientConditions"));
                            }
                            ambient_conditions__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                    }
                }
                Ok(GetAmbientConditionsResponse {
                    ambient_conditions: ambient_conditions__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("tempgrpcd.v1.GetAmbientConditionsResponse", FIELDS, GeneratedVisitor)
    }
}
