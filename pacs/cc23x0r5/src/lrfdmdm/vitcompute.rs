#[doc = "Register `VITCOMPUTE` reader"]
pub type R = crate::R<VitcomputeSpec>;
#[doc = "Register `VITCOMPUTE` writer"]
pub type W = crate::W<VitcomputeSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Start> for bool {
    #[inline(always)]
    fn from(variant: Start) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `START` writer - Internal. Only to be used through TI provided API."]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG, Start>;
impl<'a, REG> StartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Start::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Start::Zero)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, VitcomputeSpec> {
        StartW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`vitcompute::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vitcompute::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VitcomputeSpec;
impl crate::RegisterSpec for VitcomputeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vitcompute::R`](R) reader structure"]
impl crate::Readable for VitcomputeSpec {}
#[doc = "`write(|w| ..)` method takes [`vitcompute::W`](W) writer structure"]
impl crate::Writable for VitcomputeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets VITCOMPUTE to value 0"]
impl crate::Resettable for VitcomputeSpec {}
