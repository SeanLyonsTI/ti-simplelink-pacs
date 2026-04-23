#[doc = "Register `TDCSATCFG` reader"]
pub type R = crate::R<TdcsatcfgSpec>;
#[doc = "Register `TDCSATCFG` writer"]
pub type W = crate::W<TdcsatcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Limit {
    #[doc = "21: Internal. Only to be used through TI provided API."]
    R30 = 21,
    #[doc = "20: Internal. Only to be used through TI provided API."]
    R29 = 20,
    #[doc = "19: Internal. Only to be used through TI provided API."]
    R28 = 19,
    #[doc = "18: Internal. Only to be used through TI provided API."]
    R27 = 18,
    #[doc = "17: Internal. Only to be used through TI provided API."]
    R26 = 17,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    R25 = 16,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    R24 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    R23 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    R22 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    R21 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    R20 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    R19 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    R18 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    R17 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    R16 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    R15 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    R14 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    R13 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    R12 = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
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
#[doc = "Field `LIMIT` reader - Internal. Only to be used through TI provided API."]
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
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r30(&self) -> bool {
        *self == Limit::R30
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r29(&self) -> bool {
        *self == Limit::R29
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r28(&self) -> bool {
        *self == Limit::R28
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r27(&self) -> bool {
        *self == Limit::R27
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r26(&self) -> bool {
        *self == Limit::R26
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r25(&self) -> bool {
        *self == Limit::R25
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r24(&self) -> bool {
        *self == Limit::R24
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r23(&self) -> bool {
        *self == Limit::R23
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r22(&self) -> bool {
        *self == Limit::R22
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r21(&self) -> bool {
        *self == Limit::R21
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r20(&self) -> bool {
        *self == Limit::R20
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r19(&self) -> bool {
        *self == Limit::R19
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r18(&self) -> bool {
        *self == Limit::R18
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r17(&self) -> bool {
        *self == Limit::R17
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r16(&self) -> bool {
        *self == Limit::R16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r15(&self) -> bool {
        *self == Limit::R15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r14(&self) -> bool {
        *self == Limit::R14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r13(&self) -> bool {
        *self == Limit::R13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r12(&self) -> bool {
        *self == Limit::R12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Limit::None
    }
}
#[doc = "Field `LIMIT` writer - Internal. Only to be used through TI provided API."]
pub type LimitW<'a, REG> = crate::FieldWriter<'a, REG, 5, Limit>;
impl<'a, REG> LimitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r30(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R30)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r29(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R29)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r28(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R28)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r27(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R27)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r26(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R26)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r25(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R25)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r24(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R24)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r23(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R23)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r22(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R22)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r21(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R21)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r20(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R20)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r19(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R19)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r18(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R18)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r17(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R17)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r16(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r15(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r14(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r13(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r12(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::R12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Limit::None)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn limit(&self) -> LimitR {
        LimitR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn limit(&mut self) -> LimitW<TdcsatcfgSpec> {
        LimitW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcsatcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcsatcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcsatcfgSpec;
impl crate::RegisterSpec for TdcsatcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcsatcfg::R`](R) reader structure"]
impl crate::Readable for TdcsatcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcsatcfg::W`](W) writer structure"]
impl crate::Writable for TdcsatcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCSATCFG to value 0"]
impl crate::Resettable for TdcsatcfgSpec {
    const RESET_VALUE: u32 = 0;
}
