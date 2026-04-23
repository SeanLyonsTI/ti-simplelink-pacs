#[doc = "Register `CIMR` reader"]
pub type R = crate::R<CimrSpec>;
#[doc = "Register `CIMR` writer"]
pub type W = crate::W<CimrSpec>;
#[doc = "Interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Im {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Im> for bool {
    #[inline(always)]
    fn from(variant: Im) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IM` reader - Interrupt mask"]
pub type ImR = crate::BitReader<Im>;
impl ImR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Im {
        match self.bits {
            true => Im::En,
            false => Im::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Im::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Im::Dis
    }
}
#[doc = "Field `IM` writer - Interrupt mask"]
pub type ImW<'a, REG> = crate::BitWriter<'a, REG, Im>;
impl<'a, REG> ImW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Im::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Im::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Interrupt mask"]
    #[inline(always)]
    pub fn im(&self) -> ImR {
        ImR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn im(&mut self) -> ImW<CimrSpec> {
        ImW::new(self, 0)
    }
}
#[doc = "Controller interrupt mask This register controls whether a raw interrupt is promoted to a controller interrupt.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cimr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cimr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CimrSpec;
impl crate::RegisterSpec for CimrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cimr::R`](R) reader structure"]
impl crate::Readable for CimrSpec {}
#[doc = "`write(|w| ..)` method takes [`cimr::W`](W) writer structure"]
impl crate::Writable for CimrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CIMR to value 0"]
impl crate::Resettable for CimrSpec {
    const RESET_VALUE: u32 = 0;
}
