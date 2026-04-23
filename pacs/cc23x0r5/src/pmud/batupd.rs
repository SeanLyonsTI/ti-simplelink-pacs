#[doc = "Register `BATUPD` reader"]
pub type R = crate::R<BatupdSpec>;
#[doc = "Register `BATUPD` writer"]
pub type W = crate::W<BatupdSpec>;
#[doc = "Battery update status. Write 1 to clear the status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sta {
    #[doc = "1: New battery voltage present"]
    Upd = 1,
    #[doc = "0: No update since last clear"]
    Noupd = 0,
}
impl From<Sta> for bool {
    #[inline(always)]
    fn from(variant: Sta) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `STA` reader - Battery update status. Write 1 to clear the status."]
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
    #[doc = "New battery voltage present"]
    #[inline(always)]
    pub fn is_upd(&self) -> bool {
        *self == Sta::Upd
    }
    #[doc = "No update since last clear"]
    #[inline(always)]
    pub fn is_noupd(&self) -> bool {
        *self == Sta::Noupd
    }
}
#[doc = "Field `STA` writer - Battery update status. Write 1 to clear the status."]
pub type StaW<'a, REG> = crate::BitWriter<'a, REG, Sta>;
impl<'a, REG> StaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "New battery voltage present"]
    #[inline(always)]
    pub fn upd(self) -> &'a mut crate::W<REG> {
        self.variant(Sta::Upd)
    }
    #[doc = "No update since last clear"]
    #[inline(always)]
    pub fn noupd(self) -> &'a mut crate::W<REG> {
        self.variant(Sta::Noupd)
    }
}
impl R {
    #[doc = "Bit 0 - Battery update status. Write 1 to clear the status."]
    #[inline(always)]
    pub fn sta(&self) -> StaR {
        StaR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Battery update status. Write 1 to clear the status."]
    #[inline(always)]
    #[must_use]
    pub fn sta(&mut self) -> StaW<BatupdSpec> {
        StaW::new(self, 0)
    }
}
#[doc = "Battery Update Indicates BAT Updates\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`batupd::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`batupd::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BatupdSpec;
impl crate::RegisterSpec for BatupdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`batupd::R`](R) reader structure"]
impl crate::Readable for BatupdSpec {}
#[doc = "`write(|w| ..)` method takes [`batupd::W`](W) writer structure"]
impl crate::Writable for BatupdSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets BATUPD to value 0"]
impl crate::Resettable for BatupdSpec {
    const RESET_VALUE: u32 = 0;
}
