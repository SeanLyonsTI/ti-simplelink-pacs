#[doc = "Register `AONRSET1` reader"]
pub type R = crate::R<Aonrset1Spec>;
#[doc = "Register `AONRSET1` writer"]
pub type W = crate::W<Aonrset1Spec>;
#[doc = "Write 1 to set AONRSTA1.FLAG\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Flag {
    #[doc = "262143: Set all flags"]
    AllSet = 262143,
    #[doc = "0: No flags changed status"]
    Noeff = 0,
}
impl From<Flag> for u32 {
    #[inline(always)]
    fn from(variant: Flag) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Flag {
    type Ux = u32;
}
impl crate::IsEnum for Flag {}
#[doc = "Field `FLAG` writer - Write 1 to set AONRSTA1.FLAG"]
pub type FlagW<'a, REG> = crate::FieldWriter<'a, REG, 18, Flag>;
impl<'a, REG> FlagW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "Set all flags"]
    #[inline(always)]
    pub fn all_set(self) -> &'a mut crate::W<REG> {
        self.variant(Flag::AllSet)
    }
    #[doc = "No flags changed status"]
    #[inline(always)]
    pub fn noeff(self) -> &'a mut crate::W<REG> {
        self.variant(Flag::Noeff)
    }
}
impl W {
    #[doc = "Bits 0:17 - Write 1 to set AONRSTA1.FLAG"]
    #[inline(always)]
    pub fn flag(&mut self) -> FlagW<'_, Aonrset1Spec> {
        FlagW::new(self, 0)
    }
}
#[doc = "AON Register Set 1. This register sets the AON flags that can be read through AONRSTA1.FLAG.\n\nYou can [`read`](crate::Reg::read) this register and get [`aonrset1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aonrset1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Aonrset1Spec;
impl crate::RegisterSpec for Aonrset1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aonrset1::R`](R) reader structure"]
impl crate::Readable for Aonrset1Spec {}
#[doc = "`write(|w| ..)` method takes [`aonrset1::W`](W) writer structure"]
impl crate::Writable for Aonrset1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AONRSET1 to value 0"]
impl crate::Resettable for Aonrset1Spec {}
