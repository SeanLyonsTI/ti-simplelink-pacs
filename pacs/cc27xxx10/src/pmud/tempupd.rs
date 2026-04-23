#[doc = "Register `TEMPUPD` reader"]
pub type R = crate::R<TempupdSpec>;
#[doc = "Register `TEMPUPD` writer"]
pub type W = crate::W<TempupdSpec>;
#[doc = "Temperature update status. Write 1 to clear the status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sta {
    #[doc = "1: New temperature value present"]
    Upd = 1,
    #[doc = "0: No temperature update since last clear"]
    Noupd = 0,
}
impl From<Sta> for bool {
    #[inline(always)]
    fn from(variant: Sta) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STA` reader - Temperature update status. Write 1 to clear the status."]
pub type StaR = crate::BitReader<Sta>;
impl StaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sta {
        match self.bits {
            true => Sta::Upd,
            false => Sta::Noupd,
        }
    }
    #[doc = "New temperature value present"]
    #[inline(always)]
    pub fn is_upd(&self) -> bool {
        *self == Sta::Upd
    }
    #[doc = "No temperature update since last clear"]
    #[inline(always)]
    pub fn is_noupd(&self) -> bool {
        *self == Sta::Noupd
    }
}
#[doc = "Field `STA` writer - Temperature update status. Write 1 to clear the status."]
pub type StaW<'a, REG> = crate::BitWriter<'a, REG, Sta>;
impl<'a, REG> StaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "New temperature value present"]
    #[inline(always)]
    pub fn upd(self) -> &'a mut crate::W<REG> {
        self.variant(Sta::Upd)
    }
    #[doc = "No temperature update since last clear"]
    #[inline(always)]
    pub fn noupd(self) -> &'a mut crate::W<REG> {
        self.variant(Sta::Noupd)
    }
}
impl R {
    #[doc = "Bit 0 - Temperature update status. Write 1 to clear the status."]
    #[inline(always)]
    pub fn sta(&self) -> StaR {
        StaR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Temperature update status. Write 1 to clear the status."]
    #[inline(always)]
    #[must_use]
    pub fn sta(&mut self) -> StaW<TempupdSpec> {
        StaW::new(self, 0)
    }
}
#[doc = "Temperature Update Indicates TEMP Updates\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tempupd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tempupd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TempupdSpec;
impl crate::RegisterSpec for TempupdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tempupd::R`](R) reader structure"]
impl crate::Readable for TempupdSpec {}
#[doc = "`write(|w| ..)` method takes [`tempupd::W`](W) writer structure"]
impl crate::Writable for TempupdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TEMPUPD to value 0"]
impl crate::Resettable for TempupdSpec {
    const RESET_VALUE: u32 = 0;
}
