#[doc = "Register `TMUTE4` reader"]
pub type R = crate::R<Tmute4Spec>;
#[doc = "Register `TMUTE4` writer"]
pub type W = crate::W<Tmute4Spec>;
#[doc = "Field `HENSEL` reader - Internal. Only to be used through TI provided API."]
pub type HenselR = crate::FieldReader;
#[doc = "Field `HENSEL` writer - Internal. Only to be used through TI provided API."]
pub type HenselW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `LENSEL` reader - Internal. Only to be used through TI provided API."]
pub type LenselR = crate::FieldReader;
#[doc = "Field `LENSEL` writer - Internal. Only to be used through TI provided API."]
pub type LenselW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `DTIME` reader - Internal. Only to be used through TI provided API."]
pub type DtimeR = crate::FieldReader;
#[doc = "Field `DTIME` writer - Internal. Only to be used through TI provided API."]
pub type DtimeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `IPEAK` reader - DCDC: Set inductor peak current Min = 0x0 Max = 0x7 DCDC load support increases from 0x0 to 0x7"]
pub type IpeakR = crate::FieldReader;
#[doc = "Field `IPEAK` writer - DCDC: Set inductor peak current Min = 0x0 Max = 0x7 DCDC load support increases from 0x0 to 0x7"]
pub type IpeakW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `DCDCLOAD` reader - Internal. Only to be used through TI provided API."]
pub type DcdcloadR = crate::FieldReader;
#[doc = "Field `DCDCLOAD` writer - Internal. Only to be used through TI provided API."]
pub type DcdcloadW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `MIN` reader - Internal. Only to be used through TI provided API."]
pub type MinR = crate::FieldReader;
#[doc = "Field `MIN` writer - Internal. Only to be used through TI provided API."]
pub type MinW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `MED` reader - Internal. Only to be used through TI provided API."]
pub type MedR = crate::FieldReader;
#[doc = "Field `MED` writer - Internal. Only to be used through TI provided API."]
pub type MedW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `MAX` reader - Internal. Only to be used through TI provided API."]
pub type MaxR = crate::FieldReader;
#[doc = "Field `MAX` writer - Internal. Only to be used through TI provided API."]
pub type MaxW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `IOSTRCFG1` reader - Internal. Only to be used through TI provided API."]
pub type Iostrcfg1R = crate::FieldReader;
#[doc = "Field `IOSTRCFG1` writer - Internal. Only to be used through TI provided API."]
pub type Iostrcfg1W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `IOSTRCFG2` reader - Internal. Only to be used through TI provided API."]
pub type Iostrcfg2R = crate::FieldReader;
#[doc = "Field `IOSTRCFG2` writer - Internal. Only to be used through TI provided API."]
pub type Iostrcfg2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `RECHCOMPREFLVL` reader - Internal. Only to be used through TI provided API."]
pub type RechcompreflvlR = crate::FieldReader;
#[doc = "Field `RECHCOMPREFLVL` writer - Internal. Only to be used through TI provided API."]
pub type RechcompreflvlW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hensel(&self) -> HenselR {
        HenselR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lensel(&self) -> LenselR {
        LenselR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtime(&self) -> DtimeR {
        DtimeR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:10 - DCDC: Set inductor peak current Min = 0x0 Max = 0x7 DCDC load support increases from 0x0 to 0x7"]
    #[inline(always)]
    pub fn ipeak(&self) -> IpeakR {
        IpeakR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dcdcload(&self) -> DcdcloadR {
        DcdcloadR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(&self) -> MinR {
        MinR::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn med(&self) -> MedR {
        MedR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(&self) -> MaxR {
        MaxR::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iostrcfg1(&self) -> Iostrcfg1R {
        Iostrcfg1R::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bits 26:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iostrcfg2(&self) -> Iostrcfg2R {
        Iostrcfg2R::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rechcompreflvl(&self) -> RechcompreflvlR {
        RechcompreflvlR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn hensel(&mut self) -> HenselW<Tmute4Spec> {
        HenselW::new(self, 0)
    }
    #[doc = "Bits 3:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn lensel(&mut self) -> LenselW<Tmute4Spec> {
        LenselW::new(self, 3)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dtime(&mut self) -> DtimeW<Tmute4Spec> {
        DtimeW::new(self, 6)
    }
    #[doc = "Bits 8:10 - DCDC: Set inductor peak current Min = 0x0 Max = 0x7 DCDC load support increases from 0x0 to 0x7"]
    #[inline(always)]
    #[must_use]
    pub fn ipeak(&mut self) -> IpeakW<Tmute4Spec> {
        IpeakW::new(self, 8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dcdcload(&mut self) -> DcdcloadW<Tmute4Spec> {
        DcdcloadW::new(self, 11)
    }
    #[doc = "Bits 13:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn min(&mut self) -> MinW<Tmute4Spec> {
        MinW::new(self, 13)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn med(&mut self) -> MedW<Tmute4Spec> {
        MedW::new(self, 16)
    }
    #[doc = "Bits 19:21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn max(&mut self) -> MaxW<Tmute4Spec> {
        MaxW::new(self, 19)
    }
    #[doc = "Bits 22:25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iostrcfg1(&mut self) -> Iostrcfg1W<Tmute4Spec> {
        Iostrcfg1W::new(self, 22)
    }
    #[doc = "Bits 26:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn iostrcfg2(&mut self) -> Iostrcfg2W<Tmute4Spec> {
        Iostrcfg2W::new(self, 26)
    }
    #[doc = "Bits 28:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rechcompreflvl(&mut self) -> RechcompreflvlW<Tmute4Spec> {
        RechcompreflvlW::new(self, 28)
    }
}
#[doc = "TMUTE4 trim Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute4::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute4::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Tmute4Spec;
impl crate::RegisterSpec for Tmute4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tmute4::R`](R) reader structure"]
impl crate::Readable for Tmute4Spec {}
#[doc = "`write(|w| ..)` method takes [`tmute4::W`](W) writer structure"]
impl crate::Writable for Tmute4Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TMUTE4 to value 0xb02e_603f"]
impl crate::Resettable for Tmute4Spec {
    const RESET_VALUE: u32 = 0xb02e_603f;
}
