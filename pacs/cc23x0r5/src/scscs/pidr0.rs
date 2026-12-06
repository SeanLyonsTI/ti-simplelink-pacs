#[doc = "Register `PIDR0` reader"]
pub type R = crate::R<Pidr0Spec>;
#[doc = "Register `PIDR0` writer"]
pub type W = crate::W<Pidr0Spec>;
#[doc = "Field `PART_0` reader - Bits \\[7:0\\] of the component's part number. This is selected by the designer of the component."]
pub type Part0R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Bits \\[7:0\\] of the component's part number. This is selected by the designer of the component."]
    #[inline(always)]
    pub fn part_0(&self) -> Part0R {
        Part0R::new((self.bits & 0xff) as u8)
    }
}
impl W {}
#[doc = "Peripheral ID Register 0 Part of the set of Peripheral Identification registers. Contains part of the designer specific part number.\n\nYou can [`read`](crate::Reg::read) this register and get [`pidr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pidr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pidr0Spec;
impl crate::RegisterSpec for Pidr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pidr0::R`](R) reader structure"]
impl crate::Readable for Pidr0Spec {}
#[doc = "`write(|w| ..)` method takes [`pidr0::W`](W) writer structure"]
impl crate::Writable for Pidr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PIDR0 to value 0x08"]
impl crate::Resettable for Pidr0Spec {
    const RESET_VALUE: u32 = 0x08;
}
