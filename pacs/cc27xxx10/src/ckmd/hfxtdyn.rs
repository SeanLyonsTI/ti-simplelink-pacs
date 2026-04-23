#[doc = "Register `HFXTDYN` reader"]
pub type R = crate::R<HfxtdynSpec>;
#[doc = "Register `HFXTDYN` writer"]
pub type W = crate::W<HfxtdynSpec>;
#[doc = "Target HFXT Q1 cap trim\n\nValue on reset: 45"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Q1cap {
    #[doc = "63: Nominal 25C = 1.10E-11 F Stong 25C = 1.00E-11 F Weak 25C = 1.19E-11 F"]
    Cap63 = 63,
    #[doc = "62: Nominal 25C = 1.08E-11 F Stong 25C = 9.82E-12 F Weak 25C = 1.17E-11 F"]
    Cap62 = 62,
    #[doc = "61: Nominal 25C = 1.06E-11 F Stong 25C = 9.64E-12 F Weak 25C = 1.15E-11 F"]
    Cap61 = 61,
    #[doc = "60: Nominal 25C = 1.04E-11 F Stong 25C = 9.45E-12 F Weak 25C = 1.13E-11 F"]
    Cap60 = 60,
    #[doc = "59: Nominal 25C = 1.02E-11 F Stong 25C = 9.26E-12 F Weak 25C = 1.11E-11 F"]
    Cap59 = 59,
    #[doc = "58: Nominal 25C = 1.00E-11 F Stong 25C = 9.07E-12 F Weak 25C = 1.09E-11 F"]
    Cap58 = 58,
    #[doc = "57: Nominal 25C = 9.84E-12 F Stong 25C = 8.89E-12 F Weak 25C = 1.07E-11 F"]
    Cap57 = 57,
    #[doc = "56: Nominal 25C = 9.65E-12 F Stong 25C = 8.70E-12 F Weak 25C = 1.04E-11 F"]
    Cap56 = 56,
    #[doc = "55: Nominal 25C = 9.46E-12 F Stong 25C = 8.51E-12 F Weak 25C = 1.02E-11 F"]
    Cap55 = 55,
    #[doc = "54: Nominal 25C = 9.26E-12 F Stong 25C = 8.32E-12 F Weak 25C = 1.00E-11 F"]
    Cap54 = 54,
    #[doc = "53: Nominal 25C = 9.07E-12 F Stong 25C = 8.13E-12 F Weak 25C = 9.81E-12 F"]
    Cap53 = 53,
    #[doc = "52: Nominal 25C = 8.88E-12 F Stong 25C = 7.94E-12 F Weak 25C = 9.60E-12 F"]
    Cap52 = 52,
    #[doc = "51: Nominal 25C = 8.69E-12 F Stong 25C = 7.76E-12 F Weak 25C = 9.39E-12 F"]
    Cap51 = 51,
    #[doc = "50: Nominal 25C = 8.49E-12 F Stong 25C = 7.57E-12 F Weak 25C = 9.18E-12 F"]
    Cap50 = 50,
    #[doc = "49: Nominal 25C = 8.30E-12 F Stong 25C = 7.38E-12 F Weak 25C = 8.96E-12 F"]
    Cap49 = 49,
    #[doc = "48: Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    Cap48 = 48,
    #[doc = "47: Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    Cap47 = 47,
    #[doc = "46: Nominal 25C = 7.97E-12 F Stong 25C = 7.05E-12 F Weak 25C = 8.60E-12 F"]
    Cap46 = 46,
    #[doc = "45: Nominal 25C = 7.83E-12 F Stong 25C = 6.91E-12 F Weak 25C = 8.44E-12 F"]
    Cap45 = 45,
    #[doc = "44: Nominal 25C = 7.69E-12 F Stong 25C = 6.77E-12 F Weak 25C = 8.29E-12 F"]
    Cap44 = 44,
    #[doc = "43: Nominal 25C = 7.55E-12 F Stong 25C = 6.63E-12 F Weak 25C = 8.13E-12 F"]
    Cap43 = 43,
    #[doc = "42: Nominal 25C = 7.40E-12 F Stong 25C = 6.49E-12 F Weak 25C = 7.98E-12 F"]
    Cap42 = 42,
    #[doc = "41: Nominal 25C = 7.26E-12 F Stong 25C = 6.35E-12 F Weak 25C = 7.82E-12 F"]
    Cap41 = 41,
    #[doc = "40: Nominal 25C = 7.12E-12 F Stong 25C = 6.21E-12 F Weak 25C = 7.67E-12 F"]
    Cap40 = 40,
    #[doc = "39: Nominal 25C = 6.98E-12 F Stong 25C = 6.06E-12 F Weak 25C = 7.51E-12 F"]
    Cap39 = 39,
    #[doc = "38: Nominal 25C = 6.84E-12 F Stong 25C = 5.92E-12 F Weak 25C = 7.35E-12 F"]
    Cap38 = 38,
    #[doc = "37: Nominal 25C = 6.69E-12 F Stong 25C = 5.78E-12 F Weak 25C = 7.20E-12 F"]
    Cap37 = 37,
    #[doc = "36: Nominal 25C = 6.55E-12 F Stong 25C = 5.63E-12 F Weak 25C = 7.04E-12 F"]
    Cap36 = 36,
    #[doc = "35: Nominal 25C = 6.41E-12 F Stong 25C = 5.49E-12 F Weak 25C = 6.88E-12 F"]
    Cap35 = 35,
    #[doc = "34: Nominal 25C = 6.26E-12 F Stong 25C = 5.35E-12 F Weak 25C = 6.72E-12 F"]
    Cap34 = 34,
    #[doc = "33: Nominal 25C = 6.12E-12 F Stong 25C = 5.20E-12 F Weak 25C = 6.56E-12 F"]
    Cap33 = 33,
    #[doc = "32: Nominal 25C = 5.97E-12 F Stong 25C = 5.05E-12 F Weak 25C = 6.40E-12 F"]
    Cap32 = 32,
    #[doc = "31: Nominal 25C = 5.72E-12 F Stong 25C = 4.79E-12 F Weak 25C = 6.12E-12 F"]
    Cap31 = 31,
    #[doc = "30: Nominal 25C = 5.60E-12 F Stong 25C = 4.67E-12 F Weak 25C = 5.99E-12 F"]
    Cap30 = 30,
    #[doc = "29: Nominal 25C = 5.49E-12 F Stong 25C = 4.56E-12 F Weak 25C = 5.87E-12 F"]
    Cap29 = 29,
    #[doc = "28: Nominal 25C = 5.37E-12 F Stong 25C = 4.44E-12 F Weak 25C = 5.74E-12 F"]
    Cap28 = 28,
    #[doc = "27: Nominal 25C = 5.26E-12 F Stong 25C = 4.32E-12 F Weak 25C = 5.61E-12 F"]
    Cap27 = 27,
    #[doc = "26: Nominal 25C = 5.15E-12 F Stong 25C = 4.21E-12 F Weak 25C = 5.49E-12 F"]
    Cap26 = 26,
    #[doc = "25: Nominal 25C = 5.03E-12 F Stong 25C = 4.09E-12 F Weak 25C = 5.36E-12 F"]
    Cap25 = 25,
    #[doc = "24: Nominal 25C = 4.91E-12 F Stong 25C = 3.97E-12 F Weak 25C = 5.23E-12 F"]
    Cap24 = 24,
    #[doc = "23: Nominal 25C = 4.80E-12 F Stong 25C = 3.85E-12 F Weak 25C = 5.10E-12 F"]
    Cap23 = 23,
    #[doc = "22: Nominal 25C = 4.68E-12 F Stong 25C = 3.73E-12 F Weak 25C = 4.98E-12 F"]
    Cap22 = 22,
    #[doc = "21: Nominal 25C = 4.57E-12 F Stong 25C = 3.60E-12 F Weak 25C = 4.85E-12 F"]
    Cap21 = 21,
    #[doc = "20: Nominal 25C = 4.45E-12 F Stong 25C = 3.48E-12 F Weak 25C = 4.72E-12 F"]
    Cap20 = 20,
    #[doc = "19: Nominal 25C = 4.33E-12 F Stong 25C = 3.36E-12 F Weak 25C = 4.59E-12 F"]
    Cap19 = 19,
    #[doc = "18: Nominal 25C = 4.21E-12 F Stong 25C = 3.23E-12 F Weak 25C = 4.46E-12 F"]
    Cap18 = 18,
    #[doc = "17: Nominal 25C = 4.09E-12 F Stong 25C = 3.11E-12 F Weak 25C = 4.33E-12 F"]
    Cap17 = 17,
    #[doc = "16: Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    Cap16 = 16,
    #[doc = "15: Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    Cap15 = 15,
    #[doc = "14: Nominal 25C = 3.88E-12 F Stong 25C = 2.89E-12 F Weak 25C = 4.10E-12 F"]
    Cap14 = 14,
    #[doc = "13: Nominal 25C = 3.79E-12 F Stong 25C = 2.79E-12 F Weak 25C = 4.00E-12 F"]
    Cap13 = 13,
    #[doc = "12: Nominal 25C = 3.70E-12 F Stong 25C = 2.69E-12 F Weak 25C = 3.90E-12 F"]
    Cap12 = 12,
    #[doc = "11: Nominal 25C = 3.61E-12 F Stong 25C = 2.59E-12 F Weak 25C = 3.80E-12 F"]
    Cap11 = 11,
    #[doc = "10: Nominal 25C = 3.51E-12 F Stong 25C = 2.49E-12 F Weak 25C = 3.70E-12 F"]
    Cap10 = 10,
    #[doc = "9: Nominal 25C = 3.42E-12 F Stong 25C = 2.39E-12 F Weak 25C = 3.60E-12 F"]
    Cap9 = 9,
    #[doc = "8: Nominal 25C = 3.33E-12 F Stong 25C = 2.29E-12 F Weak 25C = 3.50E-12 F"]
    Cap8 = 8,
    #[doc = "7: Nominal 25C = 3.23E-12 F Stong 25C = 2.19E-12 F Weak 25C = 3.40E-12 F"]
    Cap7 = 7,
    #[doc = "6: Nominal 25C = 3.14E-12 F Stong 25C = 2.09E-12 F Weak 25C = 3.30E-12 F"]
    Cap6 = 6,
    #[doc = "5: Nominal 25C = 3.04E-12 F Stong 25C = 1.99E-12 F Weak 25C = 3.19E-12 F"]
    Cap5 = 5,
    #[doc = "4: Nominal 25C = 2.95E-12 F Stong 25C = 1.89E-12 F Weak 25C = 3.09E-12 F"]
    Cap4 = 4,
    #[doc = "3: Nominal 25C = 2.85E-12 F Stong 25C = 1.79E-12 F Weak 25C = 2.99E-12 F"]
    Cap3 = 3,
    #[doc = "2: Nominal 25C = 2.76E-12 F Stong 25C = 1.69E-12 F Weak 25C = 2.89E-12 F"]
    Cap2 = 2,
    #[doc = "1: Nominal 25C = 2.66E-12 F Stong 25C = 1.60E-12 F Weak 25C = 2.79E-12 F"]
    Cap1 = 1,
    #[doc = "0: Nominal 25C = 2.57E-12 F Stong 25C = 1.50E-12 F Weak 25C = 2.69E-12 F"]
    Cap0 = 0,
}
impl From<Q1cap> for u8 {
    #[inline(always)]
    fn from(variant: Q1cap) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Q1cap {
    type Ux = u8;
}
impl crate::IsEnum for Q1cap {}
#[doc = "Field `Q1CAP` reader - Target HFXT Q1 cap trim"]
pub type Q1capR = crate::FieldReader<Q1cap>;
impl Q1capR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Q1cap {
        match self.bits {
            63 => Q1cap::Cap63,
            62 => Q1cap::Cap62,
            61 => Q1cap::Cap61,
            60 => Q1cap::Cap60,
            59 => Q1cap::Cap59,
            58 => Q1cap::Cap58,
            57 => Q1cap::Cap57,
            56 => Q1cap::Cap56,
            55 => Q1cap::Cap55,
            54 => Q1cap::Cap54,
            53 => Q1cap::Cap53,
            52 => Q1cap::Cap52,
            51 => Q1cap::Cap51,
            50 => Q1cap::Cap50,
            49 => Q1cap::Cap49,
            48 => Q1cap::Cap48,
            47 => Q1cap::Cap47,
            46 => Q1cap::Cap46,
            45 => Q1cap::Cap45,
            44 => Q1cap::Cap44,
            43 => Q1cap::Cap43,
            42 => Q1cap::Cap42,
            41 => Q1cap::Cap41,
            40 => Q1cap::Cap40,
            39 => Q1cap::Cap39,
            38 => Q1cap::Cap38,
            37 => Q1cap::Cap37,
            36 => Q1cap::Cap36,
            35 => Q1cap::Cap35,
            34 => Q1cap::Cap34,
            33 => Q1cap::Cap33,
            32 => Q1cap::Cap32,
            31 => Q1cap::Cap31,
            30 => Q1cap::Cap30,
            29 => Q1cap::Cap29,
            28 => Q1cap::Cap28,
            27 => Q1cap::Cap27,
            26 => Q1cap::Cap26,
            25 => Q1cap::Cap25,
            24 => Q1cap::Cap24,
            23 => Q1cap::Cap23,
            22 => Q1cap::Cap22,
            21 => Q1cap::Cap21,
            20 => Q1cap::Cap20,
            19 => Q1cap::Cap19,
            18 => Q1cap::Cap18,
            17 => Q1cap::Cap17,
            16 => Q1cap::Cap16,
            15 => Q1cap::Cap15,
            14 => Q1cap::Cap14,
            13 => Q1cap::Cap13,
            12 => Q1cap::Cap12,
            11 => Q1cap::Cap11,
            10 => Q1cap::Cap10,
            9 => Q1cap::Cap9,
            8 => Q1cap::Cap8,
            7 => Q1cap::Cap7,
            6 => Q1cap::Cap6,
            5 => Q1cap::Cap5,
            4 => Q1cap::Cap4,
            3 => Q1cap::Cap3,
            2 => Q1cap::Cap2,
            1 => Q1cap::Cap1,
            0 => Q1cap::Cap0,
            _ => unreachable!(),
        }
    }
    #[doc = "Nominal 25C = 1.10E-11 F Stong 25C = 1.00E-11 F Weak 25C = 1.19E-11 F"]
    #[inline(always)]
    pub fn is_cap63(&self) -> bool {
        *self == Q1cap::Cap63
    }
    #[doc = "Nominal 25C = 1.08E-11 F Stong 25C = 9.82E-12 F Weak 25C = 1.17E-11 F"]
    #[inline(always)]
    pub fn is_cap62(&self) -> bool {
        *self == Q1cap::Cap62
    }
    #[doc = "Nominal 25C = 1.06E-11 F Stong 25C = 9.64E-12 F Weak 25C = 1.15E-11 F"]
    #[inline(always)]
    pub fn is_cap61(&self) -> bool {
        *self == Q1cap::Cap61
    }
    #[doc = "Nominal 25C = 1.04E-11 F Stong 25C = 9.45E-12 F Weak 25C = 1.13E-11 F"]
    #[inline(always)]
    pub fn is_cap60(&self) -> bool {
        *self == Q1cap::Cap60
    }
    #[doc = "Nominal 25C = 1.02E-11 F Stong 25C = 9.26E-12 F Weak 25C = 1.11E-11 F"]
    #[inline(always)]
    pub fn is_cap59(&self) -> bool {
        *self == Q1cap::Cap59
    }
    #[doc = "Nominal 25C = 1.00E-11 F Stong 25C = 9.07E-12 F Weak 25C = 1.09E-11 F"]
    #[inline(always)]
    pub fn is_cap58(&self) -> bool {
        *self == Q1cap::Cap58
    }
    #[doc = "Nominal 25C = 9.84E-12 F Stong 25C = 8.89E-12 F Weak 25C = 1.07E-11 F"]
    #[inline(always)]
    pub fn is_cap57(&self) -> bool {
        *self == Q1cap::Cap57
    }
    #[doc = "Nominal 25C = 9.65E-12 F Stong 25C = 8.70E-12 F Weak 25C = 1.04E-11 F"]
    #[inline(always)]
    pub fn is_cap56(&self) -> bool {
        *self == Q1cap::Cap56
    }
    #[doc = "Nominal 25C = 9.46E-12 F Stong 25C = 8.51E-12 F Weak 25C = 1.02E-11 F"]
    #[inline(always)]
    pub fn is_cap55(&self) -> bool {
        *self == Q1cap::Cap55
    }
    #[doc = "Nominal 25C = 9.26E-12 F Stong 25C = 8.32E-12 F Weak 25C = 1.00E-11 F"]
    #[inline(always)]
    pub fn is_cap54(&self) -> bool {
        *self == Q1cap::Cap54
    }
    #[doc = "Nominal 25C = 9.07E-12 F Stong 25C = 8.13E-12 F Weak 25C = 9.81E-12 F"]
    #[inline(always)]
    pub fn is_cap53(&self) -> bool {
        *self == Q1cap::Cap53
    }
    #[doc = "Nominal 25C = 8.88E-12 F Stong 25C = 7.94E-12 F Weak 25C = 9.60E-12 F"]
    #[inline(always)]
    pub fn is_cap52(&self) -> bool {
        *self == Q1cap::Cap52
    }
    #[doc = "Nominal 25C = 8.69E-12 F Stong 25C = 7.76E-12 F Weak 25C = 9.39E-12 F"]
    #[inline(always)]
    pub fn is_cap51(&self) -> bool {
        *self == Q1cap::Cap51
    }
    #[doc = "Nominal 25C = 8.49E-12 F Stong 25C = 7.57E-12 F Weak 25C = 9.18E-12 F"]
    #[inline(always)]
    pub fn is_cap50(&self) -> bool {
        *self == Q1cap::Cap50
    }
    #[doc = "Nominal 25C = 8.30E-12 F Stong 25C = 7.38E-12 F Weak 25C = 8.96E-12 F"]
    #[inline(always)]
    pub fn is_cap49(&self) -> bool {
        *self == Q1cap::Cap49
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn is_cap48(&self) -> bool {
        *self == Q1cap::Cap48
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn is_cap47(&self) -> bool {
        *self == Q1cap::Cap47
    }
    #[doc = "Nominal 25C = 7.97E-12 F Stong 25C = 7.05E-12 F Weak 25C = 8.60E-12 F"]
    #[inline(always)]
    pub fn is_cap46(&self) -> bool {
        *self == Q1cap::Cap46
    }
    #[doc = "Nominal 25C = 7.83E-12 F Stong 25C = 6.91E-12 F Weak 25C = 8.44E-12 F"]
    #[inline(always)]
    pub fn is_cap45(&self) -> bool {
        *self == Q1cap::Cap45
    }
    #[doc = "Nominal 25C = 7.69E-12 F Stong 25C = 6.77E-12 F Weak 25C = 8.29E-12 F"]
    #[inline(always)]
    pub fn is_cap44(&self) -> bool {
        *self == Q1cap::Cap44
    }
    #[doc = "Nominal 25C = 7.55E-12 F Stong 25C = 6.63E-12 F Weak 25C = 8.13E-12 F"]
    #[inline(always)]
    pub fn is_cap43(&self) -> bool {
        *self == Q1cap::Cap43
    }
    #[doc = "Nominal 25C = 7.40E-12 F Stong 25C = 6.49E-12 F Weak 25C = 7.98E-12 F"]
    #[inline(always)]
    pub fn is_cap42(&self) -> bool {
        *self == Q1cap::Cap42
    }
    #[doc = "Nominal 25C = 7.26E-12 F Stong 25C = 6.35E-12 F Weak 25C = 7.82E-12 F"]
    #[inline(always)]
    pub fn is_cap41(&self) -> bool {
        *self == Q1cap::Cap41
    }
    #[doc = "Nominal 25C = 7.12E-12 F Stong 25C = 6.21E-12 F Weak 25C = 7.67E-12 F"]
    #[inline(always)]
    pub fn is_cap40(&self) -> bool {
        *self == Q1cap::Cap40
    }
    #[doc = "Nominal 25C = 6.98E-12 F Stong 25C = 6.06E-12 F Weak 25C = 7.51E-12 F"]
    #[inline(always)]
    pub fn is_cap39(&self) -> bool {
        *self == Q1cap::Cap39
    }
    #[doc = "Nominal 25C = 6.84E-12 F Stong 25C = 5.92E-12 F Weak 25C = 7.35E-12 F"]
    #[inline(always)]
    pub fn is_cap38(&self) -> bool {
        *self == Q1cap::Cap38
    }
    #[doc = "Nominal 25C = 6.69E-12 F Stong 25C = 5.78E-12 F Weak 25C = 7.20E-12 F"]
    #[inline(always)]
    pub fn is_cap37(&self) -> bool {
        *self == Q1cap::Cap37
    }
    #[doc = "Nominal 25C = 6.55E-12 F Stong 25C = 5.63E-12 F Weak 25C = 7.04E-12 F"]
    #[inline(always)]
    pub fn is_cap36(&self) -> bool {
        *self == Q1cap::Cap36
    }
    #[doc = "Nominal 25C = 6.41E-12 F Stong 25C = 5.49E-12 F Weak 25C = 6.88E-12 F"]
    #[inline(always)]
    pub fn is_cap35(&self) -> bool {
        *self == Q1cap::Cap35
    }
    #[doc = "Nominal 25C = 6.26E-12 F Stong 25C = 5.35E-12 F Weak 25C = 6.72E-12 F"]
    #[inline(always)]
    pub fn is_cap34(&self) -> bool {
        *self == Q1cap::Cap34
    }
    #[doc = "Nominal 25C = 6.12E-12 F Stong 25C = 5.20E-12 F Weak 25C = 6.56E-12 F"]
    #[inline(always)]
    pub fn is_cap33(&self) -> bool {
        *self == Q1cap::Cap33
    }
    #[doc = "Nominal 25C = 5.97E-12 F Stong 25C = 5.05E-12 F Weak 25C = 6.40E-12 F"]
    #[inline(always)]
    pub fn is_cap32(&self) -> bool {
        *self == Q1cap::Cap32
    }
    #[doc = "Nominal 25C = 5.72E-12 F Stong 25C = 4.79E-12 F Weak 25C = 6.12E-12 F"]
    #[inline(always)]
    pub fn is_cap31(&self) -> bool {
        *self == Q1cap::Cap31
    }
    #[doc = "Nominal 25C = 5.60E-12 F Stong 25C = 4.67E-12 F Weak 25C = 5.99E-12 F"]
    #[inline(always)]
    pub fn is_cap30(&self) -> bool {
        *self == Q1cap::Cap30
    }
    #[doc = "Nominal 25C = 5.49E-12 F Stong 25C = 4.56E-12 F Weak 25C = 5.87E-12 F"]
    #[inline(always)]
    pub fn is_cap29(&self) -> bool {
        *self == Q1cap::Cap29
    }
    #[doc = "Nominal 25C = 5.37E-12 F Stong 25C = 4.44E-12 F Weak 25C = 5.74E-12 F"]
    #[inline(always)]
    pub fn is_cap28(&self) -> bool {
        *self == Q1cap::Cap28
    }
    #[doc = "Nominal 25C = 5.26E-12 F Stong 25C = 4.32E-12 F Weak 25C = 5.61E-12 F"]
    #[inline(always)]
    pub fn is_cap27(&self) -> bool {
        *self == Q1cap::Cap27
    }
    #[doc = "Nominal 25C = 5.15E-12 F Stong 25C = 4.21E-12 F Weak 25C = 5.49E-12 F"]
    #[inline(always)]
    pub fn is_cap26(&self) -> bool {
        *self == Q1cap::Cap26
    }
    #[doc = "Nominal 25C = 5.03E-12 F Stong 25C = 4.09E-12 F Weak 25C = 5.36E-12 F"]
    #[inline(always)]
    pub fn is_cap25(&self) -> bool {
        *self == Q1cap::Cap25
    }
    #[doc = "Nominal 25C = 4.91E-12 F Stong 25C = 3.97E-12 F Weak 25C = 5.23E-12 F"]
    #[inline(always)]
    pub fn is_cap24(&self) -> bool {
        *self == Q1cap::Cap24
    }
    #[doc = "Nominal 25C = 4.80E-12 F Stong 25C = 3.85E-12 F Weak 25C = 5.10E-12 F"]
    #[inline(always)]
    pub fn is_cap23(&self) -> bool {
        *self == Q1cap::Cap23
    }
    #[doc = "Nominal 25C = 4.68E-12 F Stong 25C = 3.73E-12 F Weak 25C = 4.98E-12 F"]
    #[inline(always)]
    pub fn is_cap22(&self) -> bool {
        *self == Q1cap::Cap22
    }
    #[doc = "Nominal 25C = 4.57E-12 F Stong 25C = 3.60E-12 F Weak 25C = 4.85E-12 F"]
    #[inline(always)]
    pub fn is_cap21(&self) -> bool {
        *self == Q1cap::Cap21
    }
    #[doc = "Nominal 25C = 4.45E-12 F Stong 25C = 3.48E-12 F Weak 25C = 4.72E-12 F"]
    #[inline(always)]
    pub fn is_cap20(&self) -> bool {
        *self == Q1cap::Cap20
    }
    #[doc = "Nominal 25C = 4.33E-12 F Stong 25C = 3.36E-12 F Weak 25C = 4.59E-12 F"]
    #[inline(always)]
    pub fn is_cap19(&self) -> bool {
        *self == Q1cap::Cap19
    }
    #[doc = "Nominal 25C = 4.21E-12 F Stong 25C = 3.23E-12 F Weak 25C = 4.46E-12 F"]
    #[inline(always)]
    pub fn is_cap18(&self) -> bool {
        *self == Q1cap::Cap18
    }
    #[doc = "Nominal 25C = 4.09E-12 F Stong 25C = 3.11E-12 F Weak 25C = 4.33E-12 F"]
    #[inline(always)]
    pub fn is_cap17(&self) -> bool {
        *self == Q1cap::Cap17
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn is_cap16(&self) -> bool {
        *self == Q1cap::Cap16
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn is_cap15(&self) -> bool {
        *self == Q1cap::Cap15
    }
    #[doc = "Nominal 25C = 3.88E-12 F Stong 25C = 2.89E-12 F Weak 25C = 4.10E-12 F"]
    #[inline(always)]
    pub fn is_cap14(&self) -> bool {
        *self == Q1cap::Cap14
    }
    #[doc = "Nominal 25C = 3.79E-12 F Stong 25C = 2.79E-12 F Weak 25C = 4.00E-12 F"]
    #[inline(always)]
    pub fn is_cap13(&self) -> bool {
        *self == Q1cap::Cap13
    }
    #[doc = "Nominal 25C = 3.70E-12 F Stong 25C = 2.69E-12 F Weak 25C = 3.90E-12 F"]
    #[inline(always)]
    pub fn is_cap12(&self) -> bool {
        *self == Q1cap::Cap12
    }
    #[doc = "Nominal 25C = 3.61E-12 F Stong 25C = 2.59E-12 F Weak 25C = 3.80E-12 F"]
    #[inline(always)]
    pub fn is_cap11(&self) -> bool {
        *self == Q1cap::Cap11
    }
    #[doc = "Nominal 25C = 3.51E-12 F Stong 25C = 2.49E-12 F Weak 25C = 3.70E-12 F"]
    #[inline(always)]
    pub fn is_cap10(&self) -> bool {
        *self == Q1cap::Cap10
    }
    #[doc = "Nominal 25C = 3.42E-12 F Stong 25C = 2.39E-12 F Weak 25C = 3.60E-12 F"]
    #[inline(always)]
    pub fn is_cap9(&self) -> bool {
        *self == Q1cap::Cap9
    }
    #[doc = "Nominal 25C = 3.33E-12 F Stong 25C = 2.29E-12 F Weak 25C = 3.50E-12 F"]
    #[inline(always)]
    pub fn is_cap8(&self) -> bool {
        *self == Q1cap::Cap8
    }
    #[doc = "Nominal 25C = 3.23E-12 F Stong 25C = 2.19E-12 F Weak 25C = 3.40E-12 F"]
    #[inline(always)]
    pub fn is_cap7(&self) -> bool {
        *self == Q1cap::Cap7
    }
    #[doc = "Nominal 25C = 3.14E-12 F Stong 25C = 2.09E-12 F Weak 25C = 3.30E-12 F"]
    #[inline(always)]
    pub fn is_cap6(&self) -> bool {
        *self == Q1cap::Cap6
    }
    #[doc = "Nominal 25C = 3.04E-12 F Stong 25C = 1.99E-12 F Weak 25C = 3.19E-12 F"]
    #[inline(always)]
    pub fn is_cap5(&self) -> bool {
        *self == Q1cap::Cap5
    }
    #[doc = "Nominal 25C = 2.95E-12 F Stong 25C = 1.89E-12 F Weak 25C = 3.09E-12 F"]
    #[inline(always)]
    pub fn is_cap4(&self) -> bool {
        *self == Q1cap::Cap4
    }
    #[doc = "Nominal 25C = 2.85E-12 F Stong 25C = 1.79E-12 F Weak 25C = 2.99E-12 F"]
    #[inline(always)]
    pub fn is_cap3(&self) -> bool {
        *self == Q1cap::Cap3
    }
    #[doc = "Nominal 25C = 2.76E-12 F Stong 25C = 1.69E-12 F Weak 25C = 2.89E-12 F"]
    #[inline(always)]
    pub fn is_cap2(&self) -> bool {
        *self == Q1cap::Cap2
    }
    #[doc = "Nominal 25C = 2.66E-12 F Stong 25C = 1.60E-12 F Weak 25C = 2.79E-12 F"]
    #[inline(always)]
    pub fn is_cap1(&self) -> bool {
        *self == Q1cap::Cap1
    }
    #[doc = "Nominal 25C = 2.57E-12 F Stong 25C = 1.50E-12 F Weak 25C = 2.69E-12 F"]
    #[inline(always)]
    pub fn is_cap0(&self) -> bool {
        *self == Q1cap::Cap0
    }
}
#[doc = "Field `Q1CAP` writer - Target HFXT Q1 cap trim"]
pub type Q1capW<'a, REG> = crate::FieldWriter<'a, REG, 6, Q1cap, crate::Safe>;
impl<'a, REG> Q1capW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Nominal 25C = 1.10E-11 F Stong 25C = 1.00E-11 F Weak 25C = 1.19E-11 F"]
    #[inline(always)]
    pub fn cap63(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap63)
    }
    #[doc = "Nominal 25C = 1.08E-11 F Stong 25C = 9.82E-12 F Weak 25C = 1.17E-11 F"]
    #[inline(always)]
    pub fn cap62(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap62)
    }
    #[doc = "Nominal 25C = 1.06E-11 F Stong 25C = 9.64E-12 F Weak 25C = 1.15E-11 F"]
    #[inline(always)]
    pub fn cap61(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap61)
    }
    #[doc = "Nominal 25C = 1.04E-11 F Stong 25C = 9.45E-12 F Weak 25C = 1.13E-11 F"]
    #[inline(always)]
    pub fn cap60(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap60)
    }
    #[doc = "Nominal 25C = 1.02E-11 F Stong 25C = 9.26E-12 F Weak 25C = 1.11E-11 F"]
    #[inline(always)]
    pub fn cap59(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap59)
    }
    #[doc = "Nominal 25C = 1.00E-11 F Stong 25C = 9.07E-12 F Weak 25C = 1.09E-11 F"]
    #[inline(always)]
    pub fn cap58(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap58)
    }
    #[doc = "Nominal 25C = 9.84E-12 F Stong 25C = 8.89E-12 F Weak 25C = 1.07E-11 F"]
    #[inline(always)]
    pub fn cap57(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap57)
    }
    #[doc = "Nominal 25C = 9.65E-12 F Stong 25C = 8.70E-12 F Weak 25C = 1.04E-11 F"]
    #[inline(always)]
    pub fn cap56(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap56)
    }
    #[doc = "Nominal 25C = 9.46E-12 F Stong 25C = 8.51E-12 F Weak 25C = 1.02E-11 F"]
    #[inline(always)]
    pub fn cap55(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap55)
    }
    #[doc = "Nominal 25C = 9.26E-12 F Stong 25C = 8.32E-12 F Weak 25C = 1.00E-11 F"]
    #[inline(always)]
    pub fn cap54(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap54)
    }
    #[doc = "Nominal 25C = 9.07E-12 F Stong 25C = 8.13E-12 F Weak 25C = 9.81E-12 F"]
    #[inline(always)]
    pub fn cap53(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap53)
    }
    #[doc = "Nominal 25C = 8.88E-12 F Stong 25C = 7.94E-12 F Weak 25C = 9.60E-12 F"]
    #[inline(always)]
    pub fn cap52(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap52)
    }
    #[doc = "Nominal 25C = 8.69E-12 F Stong 25C = 7.76E-12 F Weak 25C = 9.39E-12 F"]
    #[inline(always)]
    pub fn cap51(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap51)
    }
    #[doc = "Nominal 25C = 8.49E-12 F Stong 25C = 7.57E-12 F Weak 25C = 9.18E-12 F"]
    #[inline(always)]
    pub fn cap50(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap50)
    }
    #[doc = "Nominal 25C = 8.30E-12 F Stong 25C = 7.38E-12 F Weak 25C = 8.96E-12 F"]
    #[inline(always)]
    pub fn cap49(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap49)
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn cap48(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap48)
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn cap47(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap47)
    }
    #[doc = "Nominal 25C = 7.97E-12 F Stong 25C = 7.05E-12 F Weak 25C = 8.60E-12 F"]
    #[inline(always)]
    pub fn cap46(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap46)
    }
    #[doc = "Nominal 25C = 7.83E-12 F Stong 25C = 6.91E-12 F Weak 25C = 8.44E-12 F"]
    #[inline(always)]
    pub fn cap45(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap45)
    }
    #[doc = "Nominal 25C = 7.69E-12 F Stong 25C = 6.77E-12 F Weak 25C = 8.29E-12 F"]
    #[inline(always)]
    pub fn cap44(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap44)
    }
    #[doc = "Nominal 25C = 7.55E-12 F Stong 25C = 6.63E-12 F Weak 25C = 8.13E-12 F"]
    #[inline(always)]
    pub fn cap43(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap43)
    }
    #[doc = "Nominal 25C = 7.40E-12 F Stong 25C = 6.49E-12 F Weak 25C = 7.98E-12 F"]
    #[inline(always)]
    pub fn cap42(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap42)
    }
    #[doc = "Nominal 25C = 7.26E-12 F Stong 25C = 6.35E-12 F Weak 25C = 7.82E-12 F"]
    #[inline(always)]
    pub fn cap41(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap41)
    }
    #[doc = "Nominal 25C = 7.12E-12 F Stong 25C = 6.21E-12 F Weak 25C = 7.67E-12 F"]
    #[inline(always)]
    pub fn cap40(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap40)
    }
    #[doc = "Nominal 25C = 6.98E-12 F Stong 25C = 6.06E-12 F Weak 25C = 7.51E-12 F"]
    #[inline(always)]
    pub fn cap39(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap39)
    }
    #[doc = "Nominal 25C = 6.84E-12 F Stong 25C = 5.92E-12 F Weak 25C = 7.35E-12 F"]
    #[inline(always)]
    pub fn cap38(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap38)
    }
    #[doc = "Nominal 25C = 6.69E-12 F Stong 25C = 5.78E-12 F Weak 25C = 7.20E-12 F"]
    #[inline(always)]
    pub fn cap37(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap37)
    }
    #[doc = "Nominal 25C = 6.55E-12 F Stong 25C = 5.63E-12 F Weak 25C = 7.04E-12 F"]
    #[inline(always)]
    pub fn cap36(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap36)
    }
    #[doc = "Nominal 25C = 6.41E-12 F Stong 25C = 5.49E-12 F Weak 25C = 6.88E-12 F"]
    #[inline(always)]
    pub fn cap35(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap35)
    }
    #[doc = "Nominal 25C = 6.26E-12 F Stong 25C = 5.35E-12 F Weak 25C = 6.72E-12 F"]
    #[inline(always)]
    pub fn cap34(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap34)
    }
    #[doc = "Nominal 25C = 6.12E-12 F Stong 25C = 5.20E-12 F Weak 25C = 6.56E-12 F"]
    #[inline(always)]
    pub fn cap33(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap33)
    }
    #[doc = "Nominal 25C = 5.97E-12 F Stong 25C = 5.05E-12 F Weak 25C = 6.40E-12 F"]
    #[inline(always)]
    pub fn cap32(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap32)
    }
    #[doc = "Nominal 25C = 5.72E-12 F Stong 25C = 4.79E-12 F Weak 25C = 6.12E-12 F"]
    #[inline(always)]
    pub fn cap31(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap31)
    }
    #[doc = "Nominal 25C = 5.60E-12 F Stong 25C = 4.67E-12 F Weak 25C = 5.99E-12 F"]
    #[inline(always)]
    pub fn cap30(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap30)
    }
    #[doc = "Nominal 25C = 5.49E-12 F Stong 25C = 4.56E-12 F Weak 25C = 5.87E-12 F"]
    #[inline(always)]
    pub fn cap29(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap29)
    }
    #[doc = "Nominal 25C = 5.37E-12 F Stong 25C = 4.44E-12 F Weak 25C = 5.74E-12 F"]
    #[inline(always)]
    pub fn cap28(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap28)
    }
    #[doc = "Nominal 25C = 5.26E-12 F Stong 25C = 4.32E-12 F Weak 25C = 5.61E-12 F"]
    #[inline(always)]
    pub fn cap27(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap27)
    }
    #[doc = "Nominal 25C = 5.15E-12 F Stong 25C = 4.21E-12 F Weak 25C = 5.49E-12 F"]
    #[inline(always)]
    pub fn cap26(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap26)
    }
    #[doc = "Nominal 25C = 5.03E-12 F Stong 25C = 4.09E-12 F Weak 25C = 5.36E-12 F"]
    #[inline(always)]
    pub fn cap25(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap25)
    }
    #[doc = "Nominal 25C = 4.91E-12 F Stong 25C = 3.97E-12 F Weak 25C = 5.23E-12 F"]
    #[inline(always)]
    pub fn cap24(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap24)
    }
    #[doc = "Nominal 25C = 4.80E-12 F Stong 25C = 3.85E-12 F Weak 25C = 5.10E-12 F"]
    #[inline(always)]
    pub fn cap23(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap23)
    }
    #[doc = "Nominal 25C = 4.68E-12 F Stong 25C = 3.73E-12 F Weak 25C = 4.98E-12 F"]
    #[inline(always)]
    pub fn cap22(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap22)
    }
    #[doc = "Nominal 25C = 4.57E-12 F Stong 25C = 3.60E-12 F Weak 25C = 4.85E-12 F"]
    #[inline(always)]
    pub fn cap21(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap21)
    }
    #[doc = "Nominal 25C = 4.45E-12 F Stong 25C = 3.48E-12 F Weak 25C = 4.72E-12 F"]
    #[inline(always)]
    pub fn cap20(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap20)
    }
    #[doc = "Nominal 25C = 4.33E-12 F Stong 25C = 3.36E-12 F Weak 25C = 4.59E-12 F"]
    #[inline(always)]
    pub fn cap19(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap19)
    }
    #[doc = "Nominal 25C = 4.21E-12 F Stong 25C = 3.23E-12 F Weak 25C = 4.46E-12 F"]
    #[inline(always)]
    pub fn cap18(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap18)
    }
    #[doc = "Nominal 25C = 4.09E-12 F Stong 25C = 3.11E-12 F Weak 25C = 4.33E-12 F"]
    #[inline(always)]
    pub fn cap17(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap17)
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn cap16(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap16)
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn cap15(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap15)
    }
    #[doc = "Nominal 25C = 3.88E-12 F Stong 25C = 2.89E-12 F Weak 25C = 4.10E-12 F"]
    #[inline(always)]
    pub fn cap14(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap14)
    }
    #[doc = "Nominal 25C = 3.79E-12 F Stong 25C = 2.79E-12 F Weak 25C = 4.00E-12 F"]
    #[inline(always)]
    pub fn cap13(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap13)
    }
    #[doc = "Nominal 25C = 3.70E-12 F Stong 25C = 2.69E-12 F Weak 25C = 3.90E-12 F"]
    #[inline(always)]
    pub fn cap12(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap12)
    }
    #[doc = "Nominal 25C = 3.61E-12 F Stong 25C = 2.59E-12 F Weak 25C = 3.80E-12 F"]
    #[inline(always)]
    pub fn cap11(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap11)
    }
    #[doc = "Nominal 25C = 3.51E-12 F Stong 25C = 2.49E-12 F Weak 25C = 3.70E-12 F"]
    #[inline(always)]
    pub fn cap10(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap10)
    }
    #[doc = "Nominal 25C = 3.42E-12 F Stong 25C = 2.39E-12 F Weak 25C = 3.60E-12 F"]
    #[inline(always)]
    pub fn cap9(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap9)
    }
    #[doc = "Nominal 25C = 3.33E-12 F Stong 25C = 2.29E-12 F Weak 25C = 3.50E-12 F"]
    #[inline(always)]
    pub fn cap8(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap8)
    }
    #[doc = "Nominal 25C = 3.23E-12 F Stong 25C = 2.19E-12 F Weak 25C = 3.40E-12 F"]
    #[inline(always)]
    pub fn cap7(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap7)
    }
    #[doc = "Nominal 25C = 3.14E-12 F Stong 25C = 2.09E-12 F Weak 25C = 3.30E-12 F"]
    #[inline(always)]
    pub fn cap6(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap6)
    }
    #[doc = "Nominal 25C = 3.04E-12 F Stong 25C = 1.99E-12 F Weak 25C = 3.19E-12 F"]
    #[inline(always)]
    pub fn cap5(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap5)
    }
    #[doc = "Nominal 25C = 2.95E-12 F Stong 25C = 1.89E-12 F Weak 25C = 3.09E-12 F"]
    #[inline(always)]
    pub fn cap4(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap4)
    }
    #[doc = "Nominal 25C = 2.85E-12 F Stong 25C = 1.79E-12 F Weak 25C = 2.99E-12 F"]
    #[inline(always)]
    pub fn cap3(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap3)
    }
    #[doc = "Nominal 25C = 2.76E-12 F Stong 25C = 1.69E-12 F Weak 25C = 2.89E-12 F"]
    #[inline(always)]
    pub fn cap2(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap2)
    }
    #[doc = "Nominal 25C = 2.66E-12 F Stong 25C = 1.60E-12 F Weak 25C = 2.79E-12 F"]
    #[inline(always)]
    pub fn cap1(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap1)
    }
    #[doc = "Nominal 25C = 2.57E-12 F Stong 25C = 1.50E-12 F Weak 25C = 2.69E-12 F"]
    #[inline(always)]
    pub fn cap0(self) -> &'a mut crate::W<REG> {
        self.variant(Q1cap::Cap0)
    }
}
#[doc = "Target HFXT Q2 cap trim\n\nValue on reset: 45"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Q2cap {
    #[doc = "63: Nominal 25C = 1.10E-11 F Stong 25C = 1.00E-11 F Weak 25C = 1.19E-11 F"]
    Cap63 = 63,
    #[doc = "62: Nominal 25C = 1.08E-11 F Stong 25C = 9.82E-12 F Weak 25C = 1.17E-11 F"]
    Cap62 = 62,
    #[doc = "61: Nominal 25C = 1.06E-11 F Stong 25C = 9.64E-12 F Weak 25C = 1.15E-11 F"]
    Cap61 = 61,
    #[doc = "60: Nominal 25C = 1.04E-11 F Stong 25C = 9.45E-12 F Weak 25C = 1.13E-11 F"]
    Cap60 = 60,
    #[doc = "59: Nominal 25C = 1.02E-11 F Stong 25C = 9.26E-12 F Weak 25C = 1.11E-11 F"]
    Cap59 = 59,
    #[doc = "58: Nominal 25C = 1.00E-11 F Stong 25C = 9.07E-12 F Weak 25C = 1.09E-11 F"]
    Cap58 = 58,
    #[doc = "57: Nominal 25C = 9.84E-12 F Stong 25C = 8.89E-12 F Weak 25C = 1.07E-11 F"]
    Cap57 = 57,
    #[doc = "56: Nominal 25C = 9.65E-12 F Stong 25C = 8.70E-12 F Weak 25C = 1.04E-11 F"]
    Cap56 = 56,
    #[doc = "55: Nominal 25C = 9.46E-12 F Stong 25C = 8.51E-12 F Weak 25C = 1.02E-11 F"]
    Cap55 = 55,
    #[doc = "54: Nominal 25C = 9.26E-12 F Stong 25C = 8.32E-12 F Weak 25C = 1.00E-11 F"]
    Cap54 = 54,
    #[doc = "53: Nominal 25C = 9.07E-12 F Stong 25C = 8.13E-12 F Weak 25C = 9.81E-12 F"]
    Cap53 = 53,
    #[doc = "52: Nominal 25C = 8.88E-12 F Stong 25C = 7.94E-12 F Weak 25C = 9.60E-12 F"]
    Cap52 = 52,
    #[doc = "51: Nominal 25C = 8.69E-12 F Stong 25C = 7.76E-12 F Weak 25C = 9.39E-12 F"]
    Cap51 = 51,
    #[doc = "50: Nominal 25C = 8.49E-12 F Stong 25C = 7.57E-12 F Weak 25C = 9.18E-12 F"]
    Cap50 = 50,
    #[doc = "49: Nominal 25C = 8.30E-12 F Stong 25C = 7.38E-12 F Weak 25C = 8.96E-12 F"]
    Cap49 = 49,
    #[doc = "48: Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    Cap48 = 48,
    #[doc = "47: Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    Cap47 = 47,
    #[doc = "46: Nominal 25C = 7.97E-12 F Stong 25C = 7.05E-12 F Weak 25C = 8.60E-12 F"]
    Cap46 = 46,
    #[doc = "45: Nominal 25C = 7.83E-12 F Stong 25C = 6.91E-12 F Weak 25C = 8.44E-12 F"]
    Cap45 = 45,
    #[doc = "44: Nominal 25C = 7.69E-12 F Stong 25C = 6.77E-12 F Weak 25C = 8.29E-12 F"]
    Cap44 = 44,
    #[doc = "43: Nominal 25C = 7.55E-12 F Stong 25C = 6.63E-12 F Weak 25C = 8.13E-12 F"]
    Cap43 = 43,
    #[doc = "42: Nominal 25C = 7.40E-12 F Stong 25C = 6.49E-12 F Weak 25C = 7.98E-12 F"]
    Cap42 = 42,
    #[doc = "41: Nominal 25C = 7.26E-12 F Stong 25C = 6.35E-12 F Weak 25C = 7.82E-12 F"]
    Cap41 = 41,
    #[doc = "40: Nominal 25C = 7.12E-12 F Stong 25C = 6.21E-12 F Weak 25C = 7.67E-12 F"]
    Cap40 = 40,
    #[doc = "39: Nominal 25C = 6.98E-12 F Stong 25C = 6.06E-12 F Weak 25C = 7.51E-12 F"]
    Cap39 = 39,
    #[doc = "38: Nominal 25C = 6.84E-12 F Stong 25C = 5.92E-12 F Weak 25C = 7.35E-12 F"]
    Cap38 = 38,
    #[doc = "37: Nominal 25C = 6.69E-12 F Stong 25C = 5.78E-12 F Weak 25C = 7.20E-12 F"]
    Cap37 = 37,
    #[doc = "36: Nominal 25C = 6.55E-12 F Stong 25C = 5.63E-12 F Weak 25C = 7.04E-12 F"]
    Cap36 = 36,
    #[doc = "35: Nominal 25C = 6.41E-12 F Stong 25C = 5.49E-12 F Weak 25C = 6.88E-12 F"]
    Cap35 = 35,
    #[doc = "34: Nominal 25C = 6.26E-12 F Stong 25C = 5.35E-12 F Weak 25C = 6.72E-12 F"]
    Cap34 = 34,
    #[doc = "33: Nominal 25C = 6.12E-12 F Stong 25C = 5.20E-12 F Weak 25C = 6.56E-12 F"]
    Cap33 = 33,
    #[doc = "32: Nominal 25C = 5.97E-12 F Stong 25C = 5.05E-12 F Weak 25C = 6.40E-12 F"]
    Cap32 = 32,
    #[doc = "31: Nominal 25C = 5.72E-12 F Stong 25C = 4.79E-12 F Weak 25C = 6.12E-12 F"]
    Cap31 = 31,
    #[doc = "30: Nominal 25C = 5.60E-12 F Stong 25C = 4.67E-12 F Weak 25C = 5.99E-12 F"]
    Cap30 = 30,
    #[doc = "29: Nominal 25C = 5.49E-12 F Stong 25C = 4.56E-12 F Weak 25C = 5.87E-12 F"]
    Cap29 = 29,
    #[doc = "28: Nominal 25C = 5.37E-12 F Stong 25C = 4.44E-12 F Weak 25C = 5.74E-12 F"]
    Cap28 = 28,
    #[doc = "27: Nominal 25C = 5.26E-12 F Stong 25C = 4.32E-12 F Weak 25C = 5.61E-12 F"]
    Cap27 = 27,
    #[doc = "26: Nominal 25C = 5.15E-12 F Stong 25C = 4.21E-12 F Weak 25C = 5.49E-12 F"]
    Cap26 = 26,
    #[doc = "25: Nominal 25C = 5.03E-12 F Stong 25C = 4.09E-12 F Weak 25C = 5.36E-12 F"]
    Cap25 = 25,
    #[doc = "24: Nominal 25C = 4.91E-12 F Stong 25C = 3.97E-12 F Weak 25C = 5.23E-12 F"]
    Cap24 = 24,
    #[doc = "23: Nominal 25C = 4.80E-12 F Stong 25C = 3.85E-12 F Weak 25C = 5.10E-12 F"]
    Cap23 = 23,
    #[doc = "22: Nominal 25C = 4.68E-12 F Stong 25C = 3.73E-12 F Weak 25C = 4.98E-12 F"]
    Cap22 = 22,
    #[doc = "21: Nominal 25C = 4.57E-12 F Stong 25C = 3.60E-12 F Weak 25C = 4.85E-12 F"]
    Cap21 = 21,
    #[doc = "20: Nominal 25C = 4.45E-12 F Stong 25C = 3.48E-12 F Weak 25C = 4.72E-12 F"]
    Cap20 = 20,
    #[doc = "19: Nominal 25C = 4.33E-12 F Stong 25C = 3.36E-12 F Weak 25C = 4.59E-12 F"]
    Cap19 = 19,
    #[doc = "18: Nominal 25C = 4.21E-12 F Stong 25C = 3.23E-12 F Weak 25C = 4.46E-12 F"]
    Cap18 = 18,
    #[doc = "17: Nominal 25C = 4.09E-12 F Stong 25C = 3.11E-12 F Weak 25C = 4.33E-12 F"]
    Cap17 = 17,
    #[doc = "16: Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    Cap16 = 16,
    #[doc = "15: Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    Cap15 = 15,
    #[doc = "14: Nominal 25C = 3.88E-12 F Stong 25C = 2.89E-12 F Weak 25C = 4.10E-12 F"]
    Cap14 = 14,
    #[doc = "13: Nominal 25C = 3.79E-12 F Stong 25C = 2.79E-12 F Weak 25C = 4.00E-12 F"]
    Cap13 = 13,
    #[doc = "12: Nominal 25C = 3.70E-12 F Stong 25C = 2.69E-12 F Weak 25C = 3.90E-12 F"]
    Cap12 = 12,
    #[doc = "11: Nominal 25C = 3.61E-12 F Stong 25C = 2.59E-12 F Weak 25C = 3.80E-12 F"]
    Cap11 = 11,
    #[doc = "10: Nominal 25C = 3.51E-12 F Stong 25C = 2.49E-12 F Weak 25C = 3.70E-12 F"]
    Cap10 = 10,
    #[doc = "9: Nominal 25C = 3.42E-12 F Stong 25C = 2.39E-12 F Weak 25C = 3.60E-12 F"]
    Cap9 = 9,
    #[doc = "8: Nominal 25C = 3.33E-12 F Stong 25C = 2.29E-12 F Weak 25C = 3.50E-12 F"]
    Cap8 = 8,
    #[doc = "7: Nominal 25C = 3.23E-12 F Stong 25C = 2.19E-12 F Weak 25C = 3.40E-12 F"]
    Cap7 = 7,
    #[doc = "6: Nominal 25C = 3.14E-12 F Stong 25C = 2.09E-12 F Weak 25C = 3.30E-12 F"]
    Cap6 = 6,
    #[doc = "5: Nominal 25C = 3.04E-12 F Stong 25C = 1.99E-12 F Weak 25C = 3.19E-12 F"]
    Cap5 = 5,
    #[doc = "4: Nominal 25C = 2.95E-12 F Stong 25C = 1.89E-12 F Weak 25C = 3.09E-12 F"]
    Cap4 = 4,
    #[doc = "3: Nominal 25C = 2.85E-12 F Stong 25C = 1.79E-12 F Weak 25C = 2.99E-12 F"]
    Cap3 = 3,
    #[doc = "2: Nominal 25C = 2.76E-12 F Stong 25C = 1.69E-12 F Weak 25C = 2.89E-12 F"]
    Cap2 = 2,
    #[doc = "1: Nominal 25C = 2.66E-12 F Stong 25C = 1.60E-12 F Weak 25C = 2.79E-12 F"]
    Cap1 = 1,
    #[doc = "0: Nominal 25C = 2.57E-12 F Stong 25C = 1.50E-12 F Weak 25C = 2.69E-12 F"]
    Cap0 = 0,
}
impl From<Q2cap> for u8 {
    #[inline(always)]
    fn from(variant: Q2cap) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Q2cap {
    type Ux = u8;
}
impl crate::IsEnum for Q2cap {}
#[doc = "Field `Q2CAP` reader - Target HFXT Q2 cap trim"]
pub type Q2capR = crate::FieldReader<Q2cap>;
impl Q2capR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Q2cap {
        match self.bits {
            63 => Q2cap::Cap63,
            62 => Q2cap::Cap62,
            61 => Q2cap::Cap61,
            60 => Q2cap::Cap60,
            59 => Q2cap::Cap59,
            58 => Q2cap::Cap58,
            57 => Q2cap::Cap57,
            56 => Q2cap::Cap56,
            55 => Q2cap::Cap55,
            54 => Q2cap::Cap54,
            53 => Q2cap::Cap53,
            52 => Q2cap::Cap52,
            51 => Q2cap::Cap51,
            50 => Q2cap::Cap50,
            49 => Q2cap::Cap49,
            48 => Q2cap::Cap48,
            47 => Q2cap::Cap47,
            46 => Q2cap::Cap46,
            45 => Q2cap::Cap45,
            44 => Q2cap::Cap44,
            43 => Q2cap::Cap43,
            42 => Q2cap::Cap42,
            41 => Q2cap::Cap41,
            40 => Q2cap::Cap40,
            39 => Q2cap::Cap39,
            38 => Q2cap::Cap38,
            37 => Q2cap::Cap37,
            36 => Q2cap::Cap36,
            35 => Q2cap::Cap35,
            34 => Q2cap::Cap34,
            33 => Q2cap::Cap33,
            32 => Q2cap::Cap32,
            31 => Q2cap::Cap31,
            30 => Q2cap::Cap30,
            29 => Q2cap::Cap29,
            28 => Q2cap::Cap28,
            27 => Q2cap::Cap27,
            26 => Q2cap::Cap26,
            25 => Q2cap::Cap25,
            24 => Q2cap::Cap24,
            23 => Q2cap::Cap23,
            22 => Q2cap::Cap22,
            21 => Q2cap::Cap21,
            20 => Q2cap::Cap20,
            19 => Q2cap::Cap19,
            18 => Q2cap::Cap18,
            17 => Q2cap::Cap17,
            16 => Q2cap::Cap16,
            15 => Q2cap::Cap15,
            14 => Q2cap::Cap14,
            13 => Q2cap::Cap13,
            12 => Q2cap::Cap12,
            11 => Q2cap::Cap11,
            10 => Q2cap::Cap10,
            9 => Q2cap::Cap9,
            8 => Q2cap::Cap8,
            7 => Q2cap::Cap7,
            6 => Q2cap::Cap6,
            5 => Q2cap::Cap5,
            4 => Q2cap::Cap4,
            3 => Q2cap::Cap3,
            2 => Q2cap::Cap2,
            1 => Q2cap::Cap1,
            0 => Q2cap::Cap0,
            _ => unreachable!(),
        }
    }
    #[doc = "Nominal 25C = 1.10E-11 F Stong 25C = 1.00E-11 F Weak 25C = 1.19E-11 F"]
    #[inline(always)]
    pub fn is_cap63(&self) -> bool {
        *self == Q2cap::Cap63
    }
    #[doc = "Nominal 25C = 1.08E-11 F Stong 25C = 9.82E-12 F Weak 25C = 1.17E-11 F"]
    #[inline(always)]
    pub fn is_cap62(&self) -> bool {
        *self == Q2cap::Cap62
    }
    #[doc = "Nominal 25C = 1.06E-11 F Stong 25C = 9.64E-12 F Weak 25C = 1.15E-11 F"]
    #[inline(always)]
    pub fn is_cap61(&self) -> bool {
        *self == Q2cap::Cap61
    }
    #[doc = "Nominal 25C = 1.04E-11 F Stong 25C = 9.45E-12 F Weak 25C = 1.13E-11 F"]
    #[inline(always)]
    pub fn is_cap60(&self) -> bool {
        *self == Q2cap::Cap60
    }
    #[doc = "Nominal 25C = 1.02E-11 F Stong 25C = 9.26E-12 F Weak 25C = 1.11E-11 F"]
    #[inline(always)]
    pub fn is_cap59(&self) -> bool {
        *self == Q2cap::Cap59
    }
    #[doc = "Nominal 25C = 1.00E-11 F Stong 25C = 9.07E-12 F Weak 25C = 1.09E-11 F"]
    #[inline(always)]
    pub fn is_cap58(&self) -> bool {
        *self == Q2cap::Cap58
    }
    #[doc = "Nominal 25C = 9.84E-12 F Stong 25C = 8.89E-12 F Weak 25C = 1.07E-11 F"]
    #[inline(always)]
    pub fn is_cap57(&self) -> bool {
        *self == Q2cap::Cap57
    }
    #[doc = "Nominal 25C = 9.65E-12 F Stong 25C = 8.70E-12 F Weak 25C = 1.04E-11 F"]
    #[inline(always)]
    pub fn is_cap56(&self) -> bool {
        *self == Q2cap::Cap56
    }
    #[doc = "Nominal 25C = 9.46E-12 F Stong 25C = 8.51E-12 F Weak 25C = 1.02E-11 F"]
    #[inline(always)]
    pub fn is_cap55(&self) -> bool {
        *self == Q2cap::Cap55
    }
    #[doc = "Nominal 25C = 9.26E-12 F Stong 25C = 8.32E-12 F Weak 25C = 1.00E-11 F"]
    #[inline(always)]
    pub fn is_cap54(&self) -> bool {
        *self == Q2cap::Cap54
    }
    #[doc = "Nominal 25C = 9.07E-12 F Stong 25C = 8.13E-12 F Weak 25C = 9.81E-12 F"]
    #[inline(always)]
    pub fn is_cap53(&self) -> bool {
        *self == Q2cap::Cap53
    }
    #[doc = "Nominal 25C = 8.88E-12 F Stong 25C = 7.94E-12 F Weak 25C = 9.60E-12 F"]
    #[inline(always)]
    pub fn is_cap52(&self) -> bool {
        *self == Q2cap::Cap52
    }
    #[doc = "Nominal 25C = 8.69E-12 F Stong 25C = 7.76E-12 F Weak 25C = 9.39E-12 F"]
    #[inline(always)]
    pub fn is_cap51(&self) -> bool {
        *self == Q2cap::Cap51
    }
    #[doc = "Nominal 25C = 8.49E-12 F Stong 25C = 7.57E-12 F Weak 25C = 9.18E-12 F"]
    #[inline(always)]
    pub fn is_cap50(&self) -> bool {
        *self == Q2cap::Cap50
    }
    #[doc = "Nominal 25C = 8.30E-12 F Stong 25C = 7.38E-12 F Weak 25C = 8.96E-12 F"]
    #[inline(always)]
    pub fn is_cap49(&self) -> bool {
        *self == Q2cap::Cap49
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn is_cap48(&self) -> bool {
        *self == Q2cap::Cap48
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn is_cap47(&self) -> bool {
        *self == Q2cap::Cap47
    }
    #[doc = "Nominal 25C = 7.97E-12 F Stong 25C = 7.05E-12 F Weak 25C = 8.60E-12 F"]
    #[inline(always)]
    pub fn is_cap46(&self) -> bool {
        *self == Q2cap::Cap46
    }
    #[doc = "Nominal 25C = 7.83E-12 F Stong 25C = 6.91E-12 F Weak 25C = 8.44E-12 F"]
    #[inline(always)]
    pub fn is_cap45(&self) -> bool {
        *self == Q2cap::Cap45
    }
    #[doc = "Nominal 25C = 7.69E-12 F Stong 25C = 6.77E-12 F Weak 25C = 8.29E-12 F"]
    #[inline(always)]
    pub fn is_cap44(&self) -> bool {
        *self == Q2cap::Cap44
    }
    #[doc = "Nominal 25C = 7.55E-12 F Stong 25C = 6.63E-12 F Weak 25C = 8.13E-12 F"]
    #[inline(always)]
    pub fn is_cap43(&self) -> bool {
        *self == Q2cap::Cap43
    }
    #[doc = "Nominal 25C = 7.40E-12 F Stong 25C = 6.49E-12 F Weak 25C = 7.98E-12 F"]
    #[inline(always)]
    pub fn is_cap42(&self) -> bool {
        *self == Q2cap::Cap42
    }
    #[doc = "Nominal 25C = 7.26E-12 F Stong 25C = 6.35E-12 F Weak 25C = 7.82E-12 F"]
    #[inline(always)]
    pub fn is_cap41(&self) -> bool {
        *self == Q2cap::Cap41
    }
    #[doc = "Nominal 25C = 7.12E-12 F Stong 25C = 6.21E-12 F Weak 25C = 7.67E-12 F"]
    #[inline(always)]
    pub fn is_cap40(&self) -> bool {
        *self == Q2cap::Cap40
    }
    #[doc = "Nominal 25C = 6.98E-12 F Stong 25C = 6.06E-12 F Weak 25C = 7.51E-12 F"]
    #[inline(always)]
    pub fn is_cap39(&self) -> bool {
        *self == Q2cap::Cap39
    }
    #[doc = "Nominal 25C = 6.84E-12 F Stong 25C = 5.92E-12 F Weak 25C = 7.35E-12 F"]
    #[inline(always)]
    pub fn is_cap38(&self) -> bool {
        *self == Q2cap::Cap38
    }
    #[doc = "Nominal 25C = 6.69E-12 F Stong 25C = 5.78E-12 F Weak 25C = 7.20E-12 F"]
    #[inline(always)]
    pub fn is_cap37(&self) -> bool {
        *self == Q2cap::Cap37
    }
    #[doc = "Nominal 25C = 6.55E-12 F Stong 25C = 5.63E-12 F Weak 25C = 7.04E-12 F"]
    #[inline(always)]
    pub fn is_cap36(&self) -> bool {
        *self == Q2cap::Cap36
    }
    #[doc = "Nominal 25C = 6.41E-12 F Stong 25C = 5.49E-12 F Weak 25C = 6.88E-12 F"]
    #[inline(always)]
    pub fn is_cap35(&self) -> bool {
        *self == Q2cap::Cap35
    }
    #[doc = "Nominal 25C = 6.26E-12 F Stong 25C = 5.35E-12 F Weak 25C = 6.72E-12 F"]
    #[inline(always)]
    pub fn is_cap34(&self) -> bool {
        *self == Q2cap::Cap34
    }
    #[doc = "Nominal 25C = 6.12E-12 F Stong 25C = 5.20E-12 F Weak 25C = 6.56E-12 F"]
    #[inline(always)]
    pub fn is_cap33(&self) -> bool {
        *self == Q2cap::Cap33
    }
    #[doc = "Nominal 25C = 5.97E-12 F Stong 25C = 5.05E-12 F Weak 25C = 6.40E-12 F"]
    #[inline(always)]
    pub fn is_cap32(&self) -> bool {
        *self == Q2cap::Cap32
    }
    #[doc = "Nominal 25C = 5.72E-12 F Stong 25C = 4.79E-12 F Weak 25C = 6.12E-12 F"]
    #[inline(always)]
    pub fn is_cap31(&self) -> bool {
        *self == Q2cap::Cap31
    }
    #[doc = "Nominal 25C = 5.60E-12 F Stong 25C = 4.67E-12 F Weak 25C = 5.99E-12 F"]
    #[inline(always)]
    pub fn is_cap30(&self) -> bool {
        *self == Q2cap::Cap30
    }
    #[doc = "Nominal 25C = 5.49E-12 F Stong 25C = 4.56E-12 F Weak 25C = 5.87E-12 F"]
    #[inline(always)]
    pub fn is_cap29(&self) -> bool {
        *self == Q2cap::Cap29
    }
    #[doc = "Nominal 25C = 5.37E-12 F Stong 25C = 4.44E-12 F Weak 25C = 5.74E-12 F"]
    #[inline(always)]
    pub fn is_cap28(&self) -> bool {
        *self == Q2cap::Cap28
    }
    #[doc = "Nominal 25C = 5.26E-12 F Stong 25C = 4.32E-12 F Weak 25C = 5.61E-12 F"]
    #[inline(always)]
    pub fn is_cap27(&self) -> bool {
        *self == Q2cap::Cap27
    }
    #[doc = "Nominal 25C = 5.15E-12 F Stong 25C = 4.21E-12 F Weak 25C = 5.49E-12 F"]
    #[inline(always)]
    pub fn is_cap26(&self) -> bool {
        *self == Q2cap::Cap26
    }
    #[doc = "Nominal 25C = 5.03E-12 F Stong 25C = 4.09E-12 F Weak 25C = 5.36E-12 F"]
    #[inline(always)]
    pub fn is_cap25(&self) -> bool {
        *self == Q2cap::Cap25
    }
    #[doc = "Nominal 25C = 4.91E-12 F Stong 25C = 3.97E-12 F Weak 25C = 5.23E-12 F"]
    #[inline(always)]
    pub fn is_cap24(&self) -> bool {
        *self == Q2cap::Cap24
    }
    #[doc = "Nominal 25C = 4.80E-12 F Stong 25C = 3.85E-12 F Weak 25C = 5.10E-12 F"]
    #[inline(always)]
    pub fn is_cap23(&self) -> bool {
        *self == Q2cap::Cap23
    }
    #[doc = "Nominal 25C = 4.68E-12 F Stong 25C = 3.73E-12 F Weak 25C = 4.98E-12 F"]
    #[inline(always)]
    pub fn is_cap22(&self) -> bool {
        *self == Q2cap::Cap22
    }
    #[doc = "Nominal 25C = 4.57E-12 F Stong 25C = 3.60E-12 F Weak 25C = 4.85E-12 F"]
    #[inline(always)]
    pub fn is_cap21(&self) -> bool {
        *self == Q2cap::Cap21
    }
    #[doc = "Nominal 25C = 4.45E-12 F Stong 25C = 3.48E-12 F Weak 25C = 4.72E-12 F"]
    #[inline(always)]
    pub fn is_cap20(&self) -> bool {
        *self == Q2cap::Cap20
    }
    #[doc = "Nominal 25C = 4.33E-12 F Stong 25C = 3.36E-12 F Weak 25C = 4.59E-12 F"]
    #[inline(always)]
    pub fn is_cap19(&self) -> bool {
        *self == Q2cap::Cap19
    }
    #[doc = "Nominal 25C = 4.21E-12 F Stong 25C = 3.23E-12 F Weak 25C = 4.46E-12 F"]
    #[inline(always)]
    pub fn is_cap18(&self) -> bool {
        *self == Q2cap::Cap18
    }
    #[doc = "Nominal 25C = 4.09E-12 F Stong 25C = 3.11E-12 F Weak 25C = 4.33E-12 F"]
    #[inline(always)]
    pub fn is_cap17(&self) -> bool {
        *self == Q2cap::Cap17
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn is_cap16(&self) -> bool {
        *self == Q2cap::Cap16
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn is_cap15(&self) -> bool {
        *self == Q2cap::Cap15
    }
    #[doc = "Nominal 25C = 3.88E-12 F Stong 25C = 2.89E-12 F Weak 25C = 4.10E-12 F"]
    #[inline(always)]
    pub fn is_cap14(&self) -> bool {
        *self == Q2cap::Cap14
    }
    #[doc = "Nominal 25C = 3.79E-12 F Stong 25C = 2.79E-12 F Weak 25C = 4.00E-12 F"]
    #[inline(always)]
    pub fn is_cap13(&self) -> bool {
        *self == Q2cap::Cap13
    }
    #[doc = "Nominal 25C = 3.70E-12 F Stong 25C = 2.69E-12 F Weak 25C = 3.90E-12 F"]
    #[inline(always)]
    pub fn is_cap12(&self) -> bool {
        *self == Q2cap::Cap12
    }
    #[doc = "Nominal 25C = 3.61E-12 F Stong 25C = 2.59E-12 F Weak 25C = 3.80E-12 F"]
    #[inline(always)]
    pub fn is_cap11(&self) -> bool {
        *self == Q2cap::Cap11
    }
    #[doc = "Nominal 25C = 3.51E-12 F Stong 25C = 2.49E-12 F Weak 25C = 3.70E-12 F"]
    #[inline(always)]
    pub fn is_cap10(&self) -> bool {
        *self == Q2cap::Cap10
    }
    #[doc = "Nominal 25C = 3.42E-12 F Stong 25C = 2.39E-12 F Weak 25C = 3.60E-12 F"]
    #[inline(always)]
    pub fn is_cap9(&self) -> bool {
        *self == Q2cap::Cap9
    }
    #[doc = "Nominal 25C = 3.33E-12 F Stong 25C = 2.29E-12 F Weak 25C = 3.50E-12 F"]
    #[inline(always)]
    pub fn is_cap8(&self) -> bool {
        *self == Q2cap::Cap8
    }
    #[doc = "Nominal 25C = 3.23E-12 F Stong 25C = 2.19E-12 F Weak 25C = 3.40E-12 F"]
    #[inline(always)]
    pub fn is_cap7(&self) -> bool {
        *self == Q2cap::Cap7
    }
    #[doc = "Nominal 25C = 3.14E-12 F Stong 25C = 2.09E-12 F Weak 25C = 3.30E-12 F"]
    #[inline(always)]
    pub fn is_cap6(&self) -> bool {
        *self == Q2cap::Cap6
    }
    #[doc = "Nominal 25C = 3.04E-12 F Stong 25C = 1.99E-12 F Weak 25C = 3.19E-12 F"]
    #[inline(always)]
    pub fn is_cap5(&self) -> bool {
        *self == Q2cap::Cap5
    }
    #[doc = "Nominal 25C = 2.95E-12 F Stong 25C = 1.89E-12 F Weak 25C = 3.09E-12 F"]
    #[inline(always)]
    pub fn is_cap4(&self) -> bool {
        *self == Q2cap::Cap4
    }
    #[doc = "Nominal 25C = 2.85E-12 F Stong 25C = 1.79E-12 F Weak 25C = 2.99E-12 F"]
    #[inline(always)]
    pub fn is_cap3(&self) -> bool {
        *self == Q2cap::Cap3
    }
    #[doc = "Nominal 25C = 2.76E-12 F Stong 25C = 1.69E-12 F Weak 25C = 2.89E-12 F"]
    #[inline(always)]
    pub fn is_cap2(&self) -> bool {
        *self == Q2cap::Cap2
    }
    #[doc = "Nominal 25C = 2.66E-12 F Stong 25C = 1.60E-12 F Weak 25C = 2.79E-12 F"]
    #[inline(always)]
    pub fn is_cap1(&self) -> bool {
        *self == Q2cap::Cap1
    }
    #[doc = "Nominal 25C = 2.57E-12 F Stong 25C = 1.50E-12 F Weak 25C = 2.69E-12 F"]
    #[inline(always)]
    pub fn is_cap0(&self) -> bool {
        *self == Q2cap::Cap0
    }
}
#[doc = "Field `Q2CAP` writer - Target HFXT Q2 cap trim"]
pub type Q2capW<'a, REG> = crate::FieldWriter<'a, REG, 6, Q2cap, crate::Safe>;
impl<'a, REG> Q2capW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Nominal 25C = 1.10E-11 F Stong 25C = 1.00E-11 F Weak 25C = 1.19E-11 F"]
    #[inline(always)]
    pub fn cap63(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap63)
    }
    #[doc = "Nominal 25C = 1.08E-11 F Stong 25C = 9.82E-12 F Weak 25C = 1.17E-11 F"]
    #[inline(always)]
    pub fn cap62(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap62)
    }
    #[doc = "Nominal 25C = 1.06E-11 F Stong 25C = 9.64E-12 F Weak 25C = 1.15E-11 F"]
    #[inline(always)]
    pub fn cap61(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap61)
    }
    #[doc = "Nominal 25C = 1.04E-11 F Stong 25C = 9.45E-12 F Weak 25C = 1.13E-11 F"]
    #[inline(always)]
    pub fn cap60(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap60)
    }
    #[doc = "Nominal 25C = 1.02E-11 F Stong 25C = 9.26E-12 F Weak 25C = 1.11E-11 F"]
    #[inline(always)]
    pub fn cap59(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap59)
    }
    #[doc = "Nominal 25C = 1.00E-11 F Stong 25C = 9.07E-12 F Weak 25C = 1.09E-11 F"]
    #[inline(always)]
    pub fn cap58(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap58)
    }
    #[doc = "Nominal 25C = 9.84E-12 F Stong 25C = 8.89E-12 F Weak 25C = 1.07E-11 F"]
    #[inline(always)]
    pub fn cap57(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap57)
    }
    #[doc = "Nominal 25C = 9.65E-12 F Stong 25C = 8.70E-12 F Weak 25C = 1.04E-11 F"]
    #[inline(always)]
    pub fn cap56(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap56)
    }
    #[doc = "Nominal 25C = 9.46E-12 F Stong 25C = 8.51E-12 F Weak 25C = 1.02E-11 F"]
    #[inline(always)]
    pub fn cap55(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap55)
    }
    #[doc = "Nominal 25C = 9.26E-12 F Stong 25C = 8.32E-12 F Weak 25C = 1.00E-11 F"]
    #[inline(always)]
    pub fn cap54(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap54)
    }
    #[doc = "Nominal 25C = 9.07E-12 F Stong 25C = 8.13E-12 F Weak 25C = 9.81E-12 F"]
    #[inline(always)]
    pub fn cap53(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap53)
    }
    #[doc = "Nominal 25C = 8.88E-12 F Stong 25C = 7.94E-12 F Weak 25C = 9.60E-12 F"]
    #[inline(always)]
    pub fn cap52(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap52)
    }
    #[doc = "Nominal 25C = 8.69E-12 F Stong 25C = 7.76E-12 F Weak 25C = 9.39E-12 F"]
    #[inline(always)]
    pub fn cap51(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap51)
    }
    #[doc = "Nominal 25C = 8.49E-12 F Stong 25C = 7.57E-12 F Weak 25C = 9.18E-12 F"]
    #[inline(always)]
    pub fn cap50(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap50)
    }
    #[doc = "Nominal 25C = 8.30E-12 F Stong 25C = 7.38E-12 F Weak 25C = 8.96E-12 F"]
    #[inline(always)]
    pub fn cap49(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap49)
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn cap48(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap48)
    }
    #[doc = "Nominal 25C = 8.10E-12 F Stong 25C = 7.18E-12 F Weak 25C = 8.75E-12 F"]
    #[inline(always)]
    pub fn cap47(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap47)
    }
    #[doc = "Nominal 25C = 7.97E-12 F Stong 25C = 7.05E-12 F Weak 25C = 8.60E-12 F"]
    #[inline(always)]
    pub fn cap46(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap46)
    }
    #[doc = "Nominal 25C = 7.83E-12 F Stong 25C = 6.91E-12 F Weak 25C = 8.44E-12 F"]
    #[inline(always)]
    pub fn cap45(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap45)
    }
    #[doc = "Nominal 25C = 7.69E-12 F Stong 25C = 6.77E-12 F Weak 25C = 8.29E-12 F"]
    #[inline(always)]
    pub fn cap44(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap44)
    }
    #[doc = "Nominal 25C = 7.55E-12 F Stong 25C = 6.63E-12 F Weak 25C = 8.13E-12 F"]
    #[inline(always)]
    pub fn cap43(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap43)
    }
    #[doc = "Nominal 25C = 7.40E-12 F Stong 25C = 6.49E-12 F Weak 25C = 7.98E-12 F"]
    #[inline(always)]
    pub fn cap42(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap42)
    }
    #[doc = "Nominal 25C = 7.26E-12 F Stong 25C = 6.35E-12 F Weak 25C = 7.82E-12 F"]
    #[inline(always)]
    pub fn cap41(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap41)
    }
    #[doc = "Nominal 25C = 7.12E-12 F Stong 25C = 6.21E-12 F Weak 25C = 7.67E-12 F"]
    #[inline(always)]
    pub fn cap40(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap40)
    }
    #[doc = "Nominal 25C = 6.98E-12 F Stong 25C = 6.06E-12 F Weak 25C = 7.51E-12 F"]
    #[inline(always)]
    pub fn cap39(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap39)
    }
    #[doc = "Nominal 25C = 6.84E-12 F Stong 25C = 5.92E-12 F Weak 25C = 7.35E-12 F"]
    #[inline(always)]
    pub fn cap38(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap38)
    }
    #[doc = "Nominal 25C = 6.69E-12 F Stong 25C = 5.78E-12 F Weak 25C = 7.20E-12 F"]
    #[inline(always)]
    pub fn cap37(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap37)
    }
    #[doc = "Nominal 25C = 6.55E-12 F Stong 25C = 5.63E-12 F Weak 25C = 7.04E-12 F"]
    #[inline(always)]
    pub fn cap36(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap36)
    }
    #[doc = "Nominal 25C = 6.41E-12 F Stong 25C = 5.49E-12 F Weak 25C = 6.88E-12 F"]
    #[inline(always)]
    pub fn cap35(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap35)
    }
    #[doc = "Nominal 25C = 6.26E-12 F Stong 25C = 5.35E-12 F Weak 25C = 6.72E-12 F"]
    #[inline(always)]
    pub fn cap34(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap34)
    }
    #[doc = "Nominal 25C = 6.12E-12 F Stong 25C = 5.20E-12 F Weak 25C = 6.56E-12 F"]
    #[inline(always)]
    pub fn cap33(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap33)
    }
    #[doc = "Nominal 25C = 5.97E-12 F Stong 25C = 5.05E-12 F Weak 25C = 6.40E-12 F"]
    #[inline(always)]
    pub fn cap32(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap32)
    }
    #[doc = "Nominal 25C = 5.72E-12 F Stong 25C = 4.79E-12 F Weak 25C = 6.12E-12 F"]
    #[inline(always)]
    pub fn cap31(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap31)
    }
    #[doc = "Nominal 25C = 5.60E-12 F Stong 25C = 4.67E-12 F Weak 25C = 5.99E-12 F"]
    #[inline(always)]
    pub fn cap30(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap30)
    }
    #[doc = "Nominal 25C = 5.49E-12 F Stong 25C = 4.56E-12 F Weak 25C = 5.87E-12 F"]
    #[inline(always)]
    pub fn cap29(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap29)
    }
    #[doc = "Nominal 25C = 5.37E-12 F Stong 25C = 4.44E-12 F Weak 25C = 5.74E-12 F"]
    #[inline(always)]
    pub fn cap28(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap28)
    }
    #[doc = "Nominal 25C = 5.26E-12 F Stong 25C = 4.32E-12 F Weak 25C = 5.61E-12 F"]
    #[inline(always)]
    pub fn cap27(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap27)
    }
    #[doc = "Nominal 25C = 5.15E-12 F Stong 25C = 4.21E-12 F Weak 25C = 5.49E-12 F"]
    #[inline(always)]
    pub fn cap26(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap26)
    }
    #[doc = "Nominal 25C = 5.03E-12 F Stong 25C = 4.09E-12 F Weak 25C = 5.36E-12 F"]
    #[inline(always)]
    pub fn cap25(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap25)
    }
    #[doc = "Nominal 25C = 4.91E-12 F Stong 25C = 3.97E-12 F Weak 25C = 5.23E-12 F"]
    #[inline(always)]
    pub fn cap24(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap24)
    }
    #[doc = "Nominal 25C = 4.80E-12 F Stong 25C = 3.85E-12 F Weak 25C = 5.10E-12 F"]
    #[inline(always)]
    pub fn cap23(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap23)
    }
    #[doc = "Nominal 25C = 4.68E-12 F Stong 25C = 3.73E-12 F Weak 25C = 4.98E-12 F"]
    #[inline(always)]
    pub fn cap22(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap22)
    }
    #[doc = "Nominal 25C = 4.57E-12 F Stong 25C = 3.60E-12 F Weak 25C = 4.85E-12 F"]
    #[inline(always)]
    pub fn cap21(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap21)
    }
    #[doc = "Nominal 25C = 4.45E-12 F Stong 25C = 3.48E-12 F Weak 25C = 4.72E-12 F"]
    #[inline(always)]
    pub fn cap20(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap20)
    }
    #[doc = "Nominal 25C = 4.33E-12 F Stong 25C = 3.36E-12 F Weak 25C = 4.59E-12 F"]
    #[inline(always)]
    pub fn cap19(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap19)
    }
    #[doc = "Nominal 25C = 4.21E-12 F Stong 25C = 3.23E-12 F Weak 25C = 4.46E-12 F"]
    #[inline(always)]
    pub fn cap18(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap18)
    }
    #[doc = "Nominal 25C = 4.09E-12 F Stong 25C = 3.11E-12 F Weak 25C = 4.33E-12 F"]
    #[inline(always)]
    pub fn cap17(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap17)
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn cap16(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap16)
    }
    #[doc = "Nominal 25C = 3.97E-12 F Stong 25C = 2.98E-12 F Weak 25C = 4.20E-12 F"]
    #[inline(always)]
    pub fn cap15(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap15)
    }
    #[doc = "Nominal 25C = 3.88E-12 F Stong 25C = 2.89E-12 F Weak 25C = 4.10E-12 F"]
    #[inline(always)]
    pub fn cap14(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap14)
    }
    #[doc = "Nominal 25C = 3.79E-12 F Stong 25C = 2.79E-12 F Weak 25C = 4.00E-12 F"]
    #[inline(always)]
    pub fn cap13(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap13)
    }
    #[doc = "Nominal 25C = 3.70E-12 F Stong 25C = 2.69E-12 F Weak 25C = 3.90E-12 F"]
    #[inline(always)]
    pub fn cap12(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap12)
    }
    #[doc = "Nominal 25C = 3.61E-12 F Stong 25C = 2.59E-12 F Weak 25C = 3.80E-12 F"]
    #[inline(always)]
    pub fn cap11(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap11)
    }
    #[doc = "Nominal 25C = 3.51E-12 F Stong 25C = 2.49E-12 F Weak 25C = 3.70E-12 F"]
    #[inline(always)]
    pub fn cap10(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap10)
    }
    #[doc = "Nominal 25C = 3.42E-12 F Stong 25C = 2.39E-12 F Weak 25C = 3.60E-12 F"]
    #[inline(always)]
    pub fn cap9(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap9)
    }
    #[doc = "Nominal 25C = 3.33E-12 F Stong 25C = 2.29E-12 F Weak 25C = 3.50E-12 F"]
    #[inline(always)]
    pub fn cap8(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap8)
    }
    #[doc = "Nominal 25C = 3.23E-12 F Stong 25C = 2.19E-12 F Weak 25C = 3.40E-12 F"]
    #[inline(always)]
    pub fn cap7(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap7)
    }
    #[doc = "Nominal 25C = 3.14E-12 F Stong 25C = 2.09E-12 F Weak 25C = 3.30E-12 F"]
    #[inline(always)]
    pub fn cap6(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap6)
    }
    #[doc = "Nominal 25C = 3.04E-12 F Stong 25C = 1.99E-12 F Weak 25C = 3.19E-12 F"]
    #[inline(always)]
    pub fn cap5(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap5)
    }
    #[doc = "Nominal 25C = 2.95E-12 F Stong 25C = 1.89E-12 F Weak 25C = 3.09E-12 F"]
    #[inline(always)]
    pub fn cap4(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap4)
    }
    #[doc = "Nominal 25C = 2.85E-12 F Stong 25C = 1.79E-12 F Weak 25C = 2.99E-12 F"]
    #[inline(always)]
    pub fn cap3(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap3)
    }
    #[doc = "Nominal 25C = 2.76E-12 F Stong 25C = 1.69E-12 F Weak 25C = 2.89E-12 F"]
    #[inline(always)]
    pub fn cap2(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap2)
    }
    #[doc = "Nominal 25C = 2.66E-12 F Stong 25C = 1.60E-12 F Weak 25C = 2.79E-12 F"]
    #[inline(always)]
    pub fn cap1(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap1)
    }
    #[doc = "Nominal 25C = 2.57E-12 F Stong 25C = 1.50E-12 F Weak 25C = 2.69E-12 F"]
    #[inline(always)]
    pub fn cap0(self) -> &'a mut crate::W<REG> {
        self.variant(Q2cap::Cap0)
    }
}
#[doc = "Field `IREF` reader - Target HFXT IREF current"]
pub type IrefR = crate::FieldReader;
#[doc = "Field `IREF` writer - Target HFXT IREF current"]
pub type IrefW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `IDAC` reader - Minimum IDAC current"]
pub type IdacR = crate::FieldReader;
#[doc = "Field `IDAC` writer - Minimum IDAC current"]
pub type IdacW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `AMPTHR` reader - Minimum HFXT amplitude"]
pub type AmpthrR = crate::FieldReader;
#[doc = "Field `AMPTHR` writer - Minimum HFXT amplitude"]
pub type AmpthrW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Select the dynamic configuration. Amplitude ramping will always happen using the values in HFXTINIT, and HFXTTARG. Afterwards, this bit can be used to select between HFXTTARG and HFXTDYN. Hardware will ensure a smooth transition of analog control signals.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel {
    #[doc = "1: Select configuration in CKM.HFXTDYN0 and CKM.HFXTDYN1."]
    Dynamic = 1,
    #[doc = "0: Select configuration in CKM.HFXTTARG0 and CKM.HFXTTARG1."]
    Target = 0,
}
impl From<Sel> for bool {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SEL` reader - Select the dynamic configuration. Amplitude ramping will always happen using the values in HFXTINIT, and HFXTTARG. Afterwards, this bit can be used to select between HFXTTARG and HFXTDYN. Hardware will ensure a smooth transition of analog control signals."]
pub type SelR = crate::BitReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            true => Sel::Dynamic,
            false => Sel::Target,
        }
    }
    #[doc = "Select configuration in CKM.HFXTDYN0 and CKM.HFXTDYN1."]
    #[inline(always)]
    pub fn is_dynamic(&self) -> bool {
        *self == Sel::Dynamic
    }
    #[doc = "Select configuration in CKM.HFXTTARG0 and CKM.HFXTTARG1."]
    #[inline(always)]
    pub fn is_target(&self) -> bool {
        *self == Sel::Target
    }
}
#[doc = "Field `SEL` writer - Select the dynamic configuration. Amplitude ramping will always happen using the values in HFXTINIT, and HFXTTARG. Afterwards, this bit can be used to select between HFXTTARG and HFXTDYN. Hardware will ensure a smooth transition of analog control signals."]
pub type SelW<'a, REG> = crate::BitWriter<'a, REG, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Select configuration in CKM.HFXTDYN0 and CKM.HFXTDYN1."]
    #[inline(always)]
    pub fn dynamic(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Dynamic)
    }
    #[doc = "Select configuration in CKM.HFXTTARG0 and CKM.HFXTTARG1."]
    #[inline(always)]
    pub fn target(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Target)
    }
}
impl R {
    #[doc = "Bits 0:5 - Target HFXT Q1 cap trim"]
    #[inline(always)]
    pub fn q1cap(&self) -> Q1capR {
        Q1capR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - Target HFXT Q2 cap trim"]
    #[inline(always)]
    pub fn q2cap(&self) -> Q2capR {
        Q2capR::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:15 - Target HFXT IREF current"]
    #[inline(always)]
    pub fn iref(&self) -> IrefR {
        IrefR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:22 - Minimum IDAC current"]
    #[inline(always)]
    pub fn idac(&self) -> IdacR {
        IdacR::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bits 23:29 - Minimum HFXT amplitude"]
    #[inline(always)]
    pub fn ampthr(&self) -> AmpthrR {
        AmpthrR::new(((self.bits >> 23) & 0x7f) as u8)
    }
    #[doc = "Bit 31 - Select the dynamic configuration. Amplitude ramping will always happen using the values in HFXTINIT, and HFXTTARG. Afterwards, this bit can be used to select between HFXTTARG and HFXTDYN. Hardware will ensure a smooth transition of analog control signals."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - Target HFXT Q1 cap trim"]
    #[inline(always)]
    #[must_use]
    pub fn q1cap(&mut self) -> Q1capW<HfxtdynSpec> {
        Q1capW::new(self, 0)
    }
    #[doc = "Bits 6:11 - Target HFXT Q2 cap trim"]
    #[inline(always)]
    #[must_use]
    pub fn q2cap(&mut self) -> Q2capW<HfxtdynSpec> {
        Q2capW::new(self, 6)
    }
    #[doc = "Bits 12:15 - Target HFXT IREF current"]
    #[inline(always)]
    #[must_use]
    pub fn iref(&mut self) -> IrefW<HfxtdynSpec> {
        IrefW::new(self, 12)
    }
    #[doc = "Bits 16:22 - Minimum IDAC current"]
    #[inline(always)]
    #[must_use]
    pub fn idac(&mut self) -> IdacW<HfxtdynSpec> {
        IdacW::new(self, 16)
    }
    #[doc = "Bits 23:29 - Minimum HFXT amplitude"]
    #[inline(always)]
    #[must_use]
    pub fn ampthr(&mut self) -> AmpthrW<HfxtdynSpec> {
        AmpthrW::new(self, 23)
    }
    #[doc = "Bit 31 - Select the dynamic configuration. Amplitude ramping will always happen using the values in HFXTINIT, and HFXTTARG. Afterwards, this bit can be used to select between HFXTTARG and HFXTDYN. Hardware will ensure a smooth transition of analog control signals."]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<HfxtdynSpec> {
        SelW::new(self, 31)
    }
}
#[doc = "Alternative target values for HFXT configuration Software can change these values to dynamically transition the HFXT configuration while HFXT is running. Set SEL to select the alternative set of target values.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`hfxtdyn::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`hfxtdyn::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HfxtdynSpec;
impl crate::RegisterSpec for HfxtdynSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hfxtdyn::R`](R) reader structure"]
impl crate::Readable for HfxtdynSpec {}
#[doc = "`write(|w| ..)` method takes [`hfxtdyn::W`](W) writer structure"]
impl crate::Writable for HfxtdynSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets HFXTDYN to value 0x1446_4b6d"]
impl crate::Resettable for HfxtdynSpec {
    const RESET_VALUE: u32 = 0x1446_4b6d;
}
