#[doc = "Register `CICR` reader"]
pub type R = crate::R<CicrSpec>;
#[doc = "Register `CICR` writer"]
pub type W = crate::W<CicrSpec>;
#[doc = "Interrupt clear\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ic {
    #[doc = "1: Clear Interrupt Writing 1 to this bit clears CRIS.RIS and CMIS.MIS."]
    En = 1,
    #[doc = "0: No effect"]
    Dis = 0,
}
impl From<Ic> for bool {
    #[inline(always)]
    fn from(variant: Ic) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IC` reader - Interrupt clear"]
pub type IcR = crate::BitReader<Ic>;
impl IcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ic {
        match self.bits {
            true => Ic::En,
            false => Ic::Dis,
        }
    }
    #[doc = "Clear Interrupt Writing 1 to this bit clears CRIS.RIS and CMIS.MIS."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ic::En
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ic::Dis
    }
}
#[doc = "Field `IC` writer - Interrupt clear"]
pub type IcW<'a, REG> = crate::BitWriter<'a, REG, Ic>;
impl<'a, REG> IcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Clear Interrupt Writing 1 to this bit clears CRIS.RIS and CMIS.MIS."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ic::En)
    }
    #[doc = "No effect"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ic::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Interrupt clear"]
    #[inline(always)]
    pub fn ic(&self) -> IcR {
        IcR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Interrupt clear"]
    #[inline(always)]
    pub fn ic(&mut self) -> IcW<'_, CicrSpec> {
        IcW::new(self, 0)
    }
}
#[doc = "Controller interrupt clear This register clears the raw and masked interrupt.\n\nYou can [`read`](crate::Reg::read) this register and get [`cicr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cicr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CicrSpec;
impl crate::RegisterSpec for CicrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cicr::R`](R) reader structure"]
impl crate::Readable for CicrSpec {}
#[doc = "`write(|w| ..)` method takes [`cicr::W`](W) writer structure"]
impl crate::Writable for CicrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CICR to value 0"]
impl crate::Resettable for CicrSpec {}
