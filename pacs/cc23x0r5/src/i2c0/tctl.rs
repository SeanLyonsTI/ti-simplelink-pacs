#[doc = "Register `TCTL` reader"]
pub type R = crate::R<TctlSpec>;
#[doc = "Register `TCTL` writer"]
pub type W = crate::W<TctlSpec>;
#[doc = "This field sets the device active control\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Da {
    #[doc = "1: Enable the target operation"]
    En = 1,
    #[doc = "0: Disable the target operation"]
    Dis = 0,
}
impl From<Da> for bool {
    #[inline(always)]
    fn from(variant: Da) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DA` writer - This field sets the device active control"]
pub type DaW<'a, REG> = crate::BitWriter<'a, REG, Da>;
impl<'a, REG> DaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the target operation"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Da::En)
    }
    #[doc = "Disable the target operation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Da::Dis)
    }
}
impl W {
    #[doc = "Bit 0 - This field sets the device active control"]
    #[inline(always)]
    pub fn da(&mut self) -> DaW<'_, TctlSpec> {
        DaW::new(self, 0)
    }
}
#[doc = "Target control This registers functions as a target control register\n\nYou can [`read`](crate::Reg::read) this register and get [`tctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TctlSpec;
impl crate::RegisterSpec for TctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tctl::R`](R) reader structure"]
impl crate::Readable for TctlSpec {}
#[doc = "`write(|w| ..)` method takes [`tctl::W`](W) writer structure"]
impl crate::Writable for TctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TCTL to value 0"]
impl crate::Resettable for TctlSpec {}
