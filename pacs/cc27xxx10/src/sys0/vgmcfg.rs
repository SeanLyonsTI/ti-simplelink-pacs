#[doc = "Register `VGMCFG` reader"]
pub type R = crate::R<VgmcfgSpec>;
#[doc = "Register `VGMCFG` writer"]
pub type W = crate::W<VgmcfgSpec>;
#[doc = "Disables undershoot detector in VGM.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ushtdetdis {
    #[doc = "1: Disable"]
    Dis = 1,
    #[doc = "0: Enable"]
    En = 0,
}
impl From<Ushtdetdis> for bool {
    #[inline(always)]
    fn from(variant: Ushtdetdis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `USHTDETDIS` reader - Disables undershoot detector in VGM."]
pub type UshtdetdisR = crate::BitReader<Ushtdetdis>;
impl UshtdetdisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ushtdetdis {
        match self.bits {
            true => Ushtdetdis::Dis,
            false => Ushtdetdis::En,
        }
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ushtdetdis::Dis
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ushtdetdis::En
    }
}
#[doc = "Field `USHTDETDIS` writer - Disables undershoot detector in VGM."]
pub type UshtdetdisW<'a, REG> = crate::BitWriter<'a, REG, Ushtdetdis>;
impl<'a, REG> UshtdetdisW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ushtdetdis::Dis)
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ushtdetdis::En)
    }
}
#[doc = "Disables overshoot detector in VGM.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oshdetdis {
    #[doc = "1: Disable"]
    Dis = 1,
    #[doc = "0: Enable"]
    En = 0,
}
impl From<Oshdetdis> for bool {
    #[inline(always)]
    fn from(variant: Oshdetdis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OSHDETDIS` reader - Disables overshoot detector in VGM."]
pub type OshdetdisR = crate::BitReader<Oshdetdis>;
impl OshdetdisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Oshdetdis {
        match self.bits {
            true => Oshdetdis::Dis,
            false => Oshdetdis::En,
        }
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Oshdetdis::Dis
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Oshdetdis::En
    }
}
#[doc = "Field `OSHDETDIS` writer - Disables overshoot detector in VGM."]
pub type OshdetdisW<'a, REG> = crate::BitWriter<'a, REG, Oshdetdis>;
impl<'a, REG> OshdetdisW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Oshdetdis::Dis)
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Oshdetdis::En)
    }
}
#[doc = "Field `ATBMUXSEL` reader - These bits are used to generate VGM ATB mux selection control."]
pub type AtbmuxselR = crate::FieldReader;
#[doc = "Field `ATBMUXSEL` writer - These bits are used to generate VGM ATB mux selection control."]
pub type AtbmuxselW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `SPARE` reader - Spare bits"]
pub type SpareR = crate::FieldReader;
#[doc = "Field `SPARE` writer - Spare bits"]
pub type SpareW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `KEY` writer - Key must be written with value 0x5A for successful write to VGMCFG and to unlock register state. Write with any value other than 0x5A to KEY will be ignored and the register content is not updated. Read value of KEY is 0x0."]
pub type KeyW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 0 - Disables undershoot detector in VGM."]
    #[inline(always)]
    pub fn ushtdetdis(&self) -> UshtdetdisR {
        UshtdetdisR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Disables overshoot detector in VGM."]
    #[inline(always)]
    pub fn oshdetdis(&self) -> OshdetdisR {
        OshdetdisR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 8:11 - These bits are used to generate VGM ATB mux selection control."]
    #[inline(always)]
    pub fn atbmuxsel(&self) -> AtbmuxselR {
        AtbmuxselR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Spare bits"]
    #[inline(always)]
    pub fn spare(&self) -> SpareR {
        SpareR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Disables undershoot detector in VGM."]
    #[inline(always)]
    #[must_use]
    pub fn ushtdetdis(&mut self) -> UshtdetdisW<VgmcfgSpec> {
        UshtdetdisW::new(self, 0)
    }
    #[doc = "Bit 1 - Disables overshoot detector in VGM."]
    #[inline(always)]
    #[must_use]
    pub fn oshdetdis(&mut self) -> OshdetdisW<VgmcfgSpec> {
        OshdetdisW::new(self, 1)
    }
    #[doc = "Bits 8:11 - These bits are used to generate VGM ATB mux selection control."]
    #[inline(always)]
    #[must_use]
    pub fn atbmuxsel(&mut self) -> AtbmuxselW<VgmcfgSpec> {
        AtbmuxselW::new(self, 8)
    }
    #[doc = "Bits 16:19 - Spare bits"]
    #[inline(always)]
    #[must_use]
    pub fn spare(&mut self) -> SpareW<VgmcfgSpec> {
        SpareW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Key must be written with value 0x5A for successful write to VGMCFG and to unlock register state. Write with any value other than 0x5A to KEY will be ignored and the register content is not updated. Read value of KEY is 0x0."]
    #[inline(always)]
    #[must_use]
    pub fn key(&mut self) -> KeyW<VgmcfgSpec> {
        KeyW::new(self, 24)
    }
}
#[doc = "This register is used to configure the VGM module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vgmcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vgmcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VgmcfgSpec;
impl crate::RegisterSpec for VgmcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vgmcfg::R`](R) reader structure"]
impl crate::Readable for VgmcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`vgmcfg::W`](W) writer structure"]
impl crate::Writable for VgmcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets VGMCFG to value 0x03"]
impl crate::Resettable for VgmcfgSpec {
    const RESET_VALUE: u32 = 0x03;
}
