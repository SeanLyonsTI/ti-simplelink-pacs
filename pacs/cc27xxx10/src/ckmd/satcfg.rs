#[doc = "Register `SATCFG` reader"]
pub type R = crate::R<SatcfgSpec>;
#[doc = "Register `SATCFG` writer"]
pub type W = crate::W<SatcfgSpec>;
#[doc = "Saturation limit. The flag \\[TDC.STAT.SAT\\]
is set when the TDC counter saturates. Note that this value is given in periods, while \\[TDC.RESULT.VALUE\\]
is given in edges (periods*2). Values not enumerated are not supported\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Limit {
    #[doc = "21: TDC conversion saturates and stops after 2^30 periods."]
    R30 = 21,
    #[doc = "20: TDC conversion saturates and stops after 2^29 periods."]
    R29 = 20,
    #[doc = "19: TDC conversion saturates and stops after 2^28 periods."]
    R28 = 19,
    #[doc = "18: TDC conversion saturates and stops after 2^27 periods."]
    R27 = 18,
    #[doc = "17: TDC conversion saturates and stops after 2^26 periods."]
    R26 = 17,
    #[doc = "16: TDC conversion saturates and stops after 2^25 periods."]
    R25 = 16,
    #[doc = "15: TDC conversion saturates and stops after 2^24 periods."]
    R24 = 15,
    #[doc = "14: TDC conversion saturates and stops after 2^23 periods."]
    R23 = 14,
    #[doc = "13: TDC conversion saturates and stops after 2^22 periods."]
    R22 = 13,
    #[doc = "12: TDC conversion saturates and stops after 2^21 periods."]
    R21 = 12,
    #[doc = "11: TDC conversion saturates and stops after 2^20 periods."]
    R20 = 11,
    #[doc = "10: TDC conversion saturates and stops after 2^19 periods."]
    R19 = 10,
    #[doc = "9: TDC conversion saturates and stops after 2^18 periods."]
    R18 = 9,
    #[doc = "8: TDC conversion saturates and stops after 2^17 periods."]
    R17 = 8,
    #[doc = "7: TDC conversion saturates and stops after 2^16 periods."]
    R16 = 7,
    #[doc = "6: TDC conversion saturates and stops after 2^15 periods."]
    R15 = 6,
    #[doc = "5: TDC conversion saturates and stops after 2^14 periods."]
    R14 = 5,
    #[doc = "4: TDC conversion saturates and stops after 2^13 periods."]
    R13 = 4,
    #[doc = "3: TDC conversion saturates and stops after 2^12 periods."]
    R12 = 3,
    #[doc = "0: No saturation. An additional timer should be used to know if \\[TDC.RESULT.VALUE\\]
rolled over."]
    None = 0,
}
impl From<Limit> for u8 {
    #[inline(always)]
    fn from(variant: Limit) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Limit {
    type Ux = u8;
}
impl crate::IsEnum for Limit {}
#[doc = "Field `LIMIT` reader - Saturation limit. The flag \\[TDC.STAT.SAT\\]
is set when the TDC counter saturates. Note that this value is given in periods, while \\[TDC.RESULT.VALUE\\]
is given in edges (periods*2). Values not enumerated are not supported"]
pub type LimitR = crate::FieldReader<Limit>;
impl LimitR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Limit> {
        match self.bits {
            21 => Some(Limit::R30),
            20 => Some(Limit::R29),
            19 => Some(Limit::R28),
            18 => Some(Limit::R27),
            17 => Some(Limit::R26),
            16 => Some(Limit::R25),
            15 => Some(Limit::R24),
            14 => Some(Limit::R23),
            13 => Some(Limit::R22),
            12 => Some(Limit::R21),
            11 => Some(Limit::R20),
            10 => Some(Limit::R19),
            9 => Some(Limit::R18),
            8 => Some(Limit::R17),
            7 => Some(Limit::R16),
            6 => Some(Limit::R15),
            5 => Some(Limit::R14),
            4 => Some(Limit::R13),
            3 => Some(Limit::R12),
            0 => Some(Limit::None),
            _ => None,
        }
    }
    #[doc = "TDC conversion saturates and stops after 2^30 periods."]
    #[inline(always)]
    pub fn is_r30(&self) -> bool {
        *self == Limit::R30
    }
    #[doc = "TDC conversion saturates and stops after 2^29 periods."]
    #[inline(always)]
    pub fn is_r29(&self) -> bool {
        *self == Limit::R29
    }
    #[doc = "TDC conversion saturates and stops after 2^28 periods."]
    #[inline(always)]
    pub fn is_r28(&self) -> bool {
        *self == Limit::R28
    }
    #[doc = "TDC conversion saturates and stops after 2^27 periods."]
    #[inline(always)]
    pub fn is_r27(&self) -> bool {
        *self == Limit::R27
    }
    #[doc = "TDC conversion saturates and stops after 2^26 periods."]
    #[inline(always)]
    pub fn is_r26(&self) -> bool {
        *self == Limit::R26
    }
    #[doc = "TDC conversion saturates and stops after 2^25 periods."]
    #[inline(always)]
    pub fn is_r25(&self) -> bool {
        *self == Limit::R25
    }
    #[doc = "TDC conversion saturates and stops after 2^24 periods."]
    #[inline(always)]
    pub fn is_r24(&self) -> bool {
        *self == Limit::R24
    }
    #[doc = "TDC conversion saturates and stops after 2^23 periods."]
    #[inline(always)]
    pub fn is_r23(&self) -> bool {
        *self == Limit::R23
    }
    #[doc = "TDC conversion saturates and stops after 2^22 periods."]
    #[inline(always)]
    pub fn is_r22(&self) -> bool {
        *self == Limit::R22
    }
    #[doc = "TDC conversion saturates and stops after 2^21 periods."]
    #[inline(always)]
    pub fn is_r21(&self) -> bool {
        *self == Limit::R21
    }
    #[doc = "TDC conversion saturates and stops after 2^20 periods."]
    #[inline(always)]
    pub fn is_r20(&self) -> bool {
        *self == Limit::R20
    }
    #[doc = "TDC conversion saturates and stops after 2^19 periods."]
    #[inline(always)]
    pub fn is_r19(&self) -> bool {
        *self == Limit::R19
    }
    #[doc = "TDC conversion saturates and stops after 2^18 periods."]
    #[inline(always)]
    pub fn is_r18(&self) -> bool {
        *self == Limit::R18
    }
    #[doc = "TDC conversion saturates and stops after 2^17 periods."]
    #[inline(always)]
    pub fn is_r17(&self) -> bool {
        *self == Limit::R17
    }
    #[doc = "TDC conversion saturates and stops after 2^16 periods."]
    #[inline(always)]
    pub fn is_r16(&self) -> bool {
        *self == Limit::R16
    }
    #[doc = "TDC conversion saturates and stops after 2^15 periods."]
    #[inline(always)]
    pub fn is_r15(&self) -> bool {
        *self == Limit::R15
    }
    #[doc = "TDC conversion saturates and stops after 2^14 periods."]
    #[inline(always)]
    pub fn is_r14(&self) -> bool {
        *self == Limit::R14
    }
    #[doc = "TDC conversion saturates and stops after 2^13 periods."]
    #[inline(always)]
    pub fn is_r13(&self) -> bool {
        *self == Limit::R13
    }
    #[doc = "TDC conversion saturates and stops after 2^12 periods."]
    #[inline(always)]
    pub fn is_r12(&self) -> bool {
        *self == Limit::R12
    }
    #[doc = "No saturation. An additional timer should be used to know if \\[TDC.RESULT.VALUE\\]
rolled over."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Limit::None
    }
}
#[doc = "Field `LIMIT` writer - Saturation limit. The flag \\[TDC.STAT.SAT\\]
is set when the TDC counter saturates. Note that this value is given in periods, while \\[TDC.RESULT.VALUE\\]
is given in edges (periods*2). Values not enumerated are not supported"]
pub type LimitW<'a, REG> = crate::FieldWriter<'a, REG, 5, Limit>;
impl<'a, REG> LimitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "TDC conversion saturates and stops after 2^30 periods."]
    #[inline(always)]
    pub fn r30(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R30)
    }
    #[doc = "TDC conversion saturates and stops after 2^29 periods."]
    #[inline(always)]
    pub fn r29(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R29)
    }
    #[doc = "TDC conversion saturates and stops after 2^28 periods."]
    #[inline(always)]
    pub fn r28(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R28)
    }
    #[doc = "TDC conversion saturates and stops after 2^27 periods."]
    #[inline(always)]
    pub fn r27(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R27)
    }
    #[doc = "TDC conversion saturates and stops after 2^26 periods."]
    #[inline(always)]
    pub fn r26(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R26)
    }
    #[doc = "TDC conversion saturates and stops after 2^25 periods."]
    #[inline(always)]
    pub fn r25(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R25)
    }
    #[doc = "TDC conversion saturates and stops after 2^24 periods."]
    #[inline(always)]
    pub fn r24(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R24)
    }
    #[doc = "TDC conversion saturates and stops after 2^23 periods."]
    #[inline(always)]
    pub fn r23(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R23)
    }
    #[doc = "TDC conversion saturates and stops after 2^22 periods."]
    #[inline(always)]
    pub fn r22(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R22)
    }
    #[doc = "TDC conversion saturates and stops after 2^21 periods."]
    #[inline(always)]
    pub fn r21(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R21)
    }
    #[doc = "TDC conversion saturates and stops after 2^20 periods."]
    #[inline(always)]
    pub fn r20(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R20)
    }
    #[doc = "TDC conversion saturates and stops after 2^19 periods."]
    #[inline(always)]
    pub fn r19(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R19)
    }
    #[doc = "TDC conversion saturates and stops after 2^18 periods."]
    #[inline(always)]
    pub fn r18(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R18)
    }
    #[doc = "TDC conversion saturates and stops after 2^17 periods."]
    #[inline(always)]
    pub fn r17(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R17)
    }
    #[doc = "TDC conversion saturates and stops after 2^16 periods."]
    #[inline(always)]
    pub fn r16(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R16)
    }
    #[doc = "TDC conversion saturates and stops after 2^15 periods."]
    #[inline(always)]
    pub fn r15(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R15)
    }
    #[doc = "TDC conversion saturates and stops after 2^14 periods."]
    #[inline(always)]
    pub fn r14(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R14)
    }
    #[doc = "TDC conversion saturates and stops after 2^13 periods."]
    #[inline(always)]
    pub fn r13(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R13)
    }
    #[doc = "TDC conversion saturates and stops after 2^12 periods."]
    #[inline(always)]
    pub fn r12(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R12)
    }
    #[doc = "No saturation. An additional timer should be used to know if \\[TDC.RESULT.VALUE\\]
rolled over."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::None)
    }
}
impl R {
    #[doc = "Bits 0:4 - Saturation limit. The flag \\[TDC.STAT.SAT\\]
is set when the TDC counter saturates. Note that this value is given in periods, while \\[TDC.RESULT.VALUE\\]
is given in edges (periods*2). Values not enumerated are not supported"]
    #[inline(always)]
    pub fn limit(&self) -> LimitR {
        LimitR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Saturation limit. The flag \\[TDC.STAT.SAT\\]
is set when the TDC counter saturates. Note that this value is given in periods, while \\[TDC.RESULT.VALUE\\]
is given in edges (periods*2). Values not enumerated are not supported"]
    #[inline(always)]
    #[must_use]
    pub fn limit(&mut self) -> LimitW<SatcfgSpec> {
        LimitW::new(self, 0)
    }
}
#[doc = "Saturation Configuration\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`satcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`satcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SatcfgSpec;
impl crate::RegisterSpec for SatcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`satcfg::R`](R) reader structure"]
impl crate::Readable for SatcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`satcfg::W`](W) writer structure"]
impl crate::Writable for SatcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets SATCFG to value 0"]
impl crate::Resettable for SatcfgSpec {
    const RESET_VALUE: u32 = 0;
}
