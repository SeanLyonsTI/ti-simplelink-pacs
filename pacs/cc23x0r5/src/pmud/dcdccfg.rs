#[doc = "Register `DCDCCFG` reader"]
pub type R = crate::R<DcdccfgSpec>;
#[doc = "Register `DCDCCFG` writer"]
pub type W = crate::W<DcdccfgSpec>;
#[doc = "This bit is used to enable DCDC load meter. Software can obtain DCDC load meter value from DCDCSTAT regiser and adjust IPEAK setting in SYS0.TDCDC register accordingly.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lmen {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Lmen> for bool {
    #[inline(always)]
    fn from(variant: Lmen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LMEN` reader - This bit is used to enable DCDC load meter. Software can obtain DCDC load meter value from DCDCSTAT regiser and adjust IPEAK setting in SYS0.TDCDC register accordingly."]
pub type LmenR = crate::BitReader<Lmen>;
impl LmenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lmen {
        match self.bits {
            true => Lmen::En,
            false => Lmen::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lmen::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lmen::Dis
    }
}
#[doc = "Field `LMEN` writer - This bit is used to enable DCDC load meter. Software can obtain DCDC load meter value from DCDCSTAT regiser and adjust IPEAK setting in SYS0.TDCDC register accordingly."]
pub type LmenW<'a, REG> = crate::BitWriter<'a, REG, Lmen>;
impl<'a, REG> LmenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lmen::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lmen::Dis)
    }
}
#[doc = "This bit is used to enable adaptive IPEAK adjustment scheme in hardware. When this bit is set, DCDC IPEAK value is automatically adjusted to suitable value by sensing the DCDC load meter output for better DCDC operational efficiency.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdpIpeakEn {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<AdpIpeakEn> for bool {
    #[inline(always)]
    fn from(variant: AdpIpeakEn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ADP_IPEAK_EN` reader - This bit is used to enable adaptive IPEAK adjustment scheme in hardware. When this bit is set, DCDC IPEAK value is automatically adjusted to suitable value by sensing the DCDC load meter output for better DCDC operational efficiency."]
pub type AdpIpeakEnR = crate::BitReader<AdpIpeakEn>;
impl AdpIpeakEnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> AdpIpeakEn {
        match self.bits {
            true => AdpIpeakEn::En,
            false => AdpIpeakEn::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == AdpIpeakEn::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == AdpIpeakEn::Dis
    }
}
#[doc = "Field `ADP_IPEAK_EN` writer - This bit is used to enable adaptive IPEAK adjustment scheme in hardware. When this bit is set, DCDC IPEAK value is automatically adjusted to suitable value by sensing the DCDC load meter output for better DCDC operational efficiency."]
pub type AdpIpeakEnW<'a, REG> = crate::BitWriter<'a, REG, AdpIpeakEn>;
impl<'a, REG> AdpIpeakEnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(AdpIpeakEn::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(AdpIpeakEn::Dis)
    }
}
#[doc = "Field `LM_LOWTH` reader - DCDC load meter low threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
pub type LmLowthR = crate::FieldReader;
#[doc = "Field `LM_LOWTH` writer - DCDC load meter low threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
pub type LmLowthW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `LM_HIGHTH` reader - DCDC load meter high threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
pub type LmHighthR = crate::FieldReader;
#[doc = "Field `LM_HIGHTH` writer - DCDC load meter high threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
pub type LmHighthW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bit 0 - This bit is used to enable DCDC load meter. Software can obtain DCDC load meter value from DCDCSTAT regiser and adjust IPEAK setting in SYS0.TDCDC register accordingly."]
    #[inline(always)]
    pub fn lmen(&self) -> LmenR {
        LmenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - This bit is used to enable adaptive IPEAK adjustment scheme in hardware. When this bit is set, DCDC IPEAK value is automatically adjusted to suitable value by sensing the DCDC load meter output for better DCDC operational efficiency."]
    #[inline(always)]
    pub fn adp_ipeak_en(&self) -> AdpIpeakEnR {
        AdpIpeakEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:14 - DCDC load meter low threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
    #[inline(always)]
    pub fn lm_lowth(&self) -> LmLowthR {
        LmLowthR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bits 16:22 - DCDC load meter high threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
    #[inline(always)]
    pub fn lm_highth(&self) -> LmHighthR {
        LmHighthR::new(((self.bits >> 16) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - This bit is used to enable DCDC load meter. Software can obtain DCDC load meter value from DCDCSTAT regiser and adjust IPEAK setting in SYS0.TDCDC register accordingly."]
    #[inline(always)]
    #[must_use]
    pub fn lmen(&mut self) -> LmenW<DcdccfgSpec> {
        LmenW::new(self, 0)
    }
    #[doc = "Bit 4 - This bit is used to enable adaptive IPEAK adjustment scheme in hardware. When this bit is set, DCDC IPEAK value is automatically adjusted to suitable value by sensing the DCDC load meter output for better DCDC operational efficiency."]
    #[inline(always)]
    #[must_use]
    pub fn adp_ipeak_en(&mut self) -> AdpIpeakEnW<DcdccfgSpec> {
        AdpIpeakEnW::new(self, 4)
    }
    #[doc = "Bits 8:14 - DCDC load meter low threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
    #[inline(always)]
    #[must_use]
    pub fn lm_lowth(&mut self) -> LmLowthW<DcdccfgSpec> {
        LmLowthW::new(self, 8)
    }
    #[doc = "Bits 16:22 - DCDC load meter high threshold value for adaptive IPEAK adjustment. DCDC load meter output is in percentage scale so the applicable values are 'd1 to 'd100. Values from 'd101 to 'd127 are invalid and not to be used."]
    #[inline(always)]
    #[must_use]
    pub fn lm_highth(&mut self) -> LmHighthW<DcdccfgSpec> {
        LmHighthW::new(self, 16)
    }
}
#[doc = "DCDC configuration register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcdccfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcdccfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcdccfgSpec;
impl crate::RegisterSpec for DcdccfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcdccfg::R`](R) reader structure"]
impl crate::Readable for DcdccfgSpec {}
#[doc = "`write(|w| ..)` method takes [`dcdccfg::W`](W) writer structure"]
impl crate::Writable for DcdccfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCDCCFG to value 0"]
impl crate::Resettable for DcdccfgSpec {
    const RESET_VALUE: u32 = 0;
}
