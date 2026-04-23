#[doc = "Register `ADCDIGCONF` reader"]
pub type R = crate::R<AdcdigconfSpec>;
#[doc = "Register `ADCDIGCONF` writer"]
pub type W = crate::W<AdcdigconfSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ibranchen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Ibranchen> for bool {
    #[inline(always)]
    fn from(variant: Ibranchen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IBRANCHEN` reader - Internal. Only to be used through TI provided API."]
pub type IbranchenR = crate::BitReader<Ibranchen>;
impl IbranchenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ibranchen {
        match self.bits {
            true => Ibranchen::On,
            false => Ibranchen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Ibranchen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Ibranchen::Off
    }
}
#[doc = "Field `IBRANCHEN` writer - Internal. Only to be used through TI provided API."]
pub type IbranchenW<'a, REG> = crate::BitWriter<'a, REG, Ibranchen>;
impl<'a, REG> IbranchenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Ibranchen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Ibranchen::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qbranchen {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Qbranchen> for bool {
    #[inline(always)]
    fn from(variant: Qbranchen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `QBRANCHEN` reader - Internal. Only to be used through TI provided API."]
pub type QbranchenR = crate::BitReader<Qbranchen>;
impl QbranchenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Qbranchen {
        match self.bits {
            true => Qbranchen::On,
            false => Qbranchen::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Qbranchen::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Qbranchen::Off
    }
}
#[doc = "Field `QBRANCHEN` writer - Internal. Only to be used through TI provided API."]
pub type QbranchenW<'a, REG> = crate::BitWriter<'a, REG, Qbranchen>;
impl<'a, REG> QbranchenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Qbranchen::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Qbranchen::Off)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ibranchen(&self) -> IbranchenR {
        IbranchenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn qbranchen(&self) -> QbranchenR {
        QbranchenR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ibranchen(&mut self) -> IbranchenW<AdcdigconfSpec> {
        IbranchenW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn qbranchen(&mut self) -> QbranchenW<AdcdigconfSpec> {
        QbranchenW::new(self, 1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`adcdigconf::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`adcdigconf::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AdcdigconfSpec;
impl crate::RegisterSpec for AdcdigconfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`adcdigconf::R`](R) reader structure"]
impl crate::Readable for AdcdigconfSpec {}
#[doc = "`write(|w| ..)` method takes [`adcdigconf::W`](W) writer structure"]
impl crate::Writable for AdcdigconfSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ADCDIGCONF to value 0"]
impl crate::Resettable for AdcdigconfSpec {
    const RESET_VALUE: u32 = 0;
}
