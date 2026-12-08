#[doc = "Register `WEPRAUX` reader"]
pub type R = crate::R<WeprauxSpec>;
#[doc = "Register `WEPRAUX` writer"]
pub type W = crate::W<WeprauxSpec>;
#[doc = "Field `WEPRNMN` reader - Flash non main region write/erase protection configuration value."]
pub type WeprnmnR = crate::BitReader;
#[doc = "Field `WEPRNMN` writer - Flash non main region write/erase protection configuration value."]
pub type WeprnmnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WEPRTRM` reader - Flash trim region write/erase protection configuration value."]
pub type WeprtrmR = crate::BitReader;
#[doc = "Field `WEPRTRM` writer - Flash trim region write/erase protection configuration value."]
pub type WeprtrmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WEPREGR` reader - Flash engr region write/erase protection configuration value."]
pub type WepregrR = crate::BitReader;
#[doc = "Field `WEPREGR` writer - Flash engr region write/erase protection configuration value."]
pub type WepregrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Flash non main region write/erase protection configuration value."]
    #[inline(always)]
    pub fn weprnmn(&self) -> WeprnmnR {
        WeprnmnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Flash trim region write/erase protection configuration value."]
    #[inline(always)]
    pub fn weprtrm(&self) -> WeprtrmR {
        WeprtrmR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Flash engr region write/erase protection configuration value."]
    #[inline(always)]
    pub fn wepregr(&self) -> WepregrR {
        WepregrR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Flash non main region write/erase protection configuration value."]
    #[inline(always)]
    pub fn weprnmn(&mut self) -> WeprnmnW<'_, WeprauxSpec> {
        WeprnmnW::new(self, 0)
    }
    #[doc = "Bit 1 - Flash trim region write/erase protection configuration value."]
    #[inline(always)]
    pub fn weprtrm(&mut self) -> WeprtrmW<'_, WeprauxSpec> {
        WeprtrmW::new(self, 1)
    }
    #[doc = "Bit 2 - Flash engr region write/erase protection configuration value."]
    #[inline(always)]
    pub fn wepregr(&mut self) -> WepregrW<'_, WeprauxSpec> {
        WepregrW::new(self, 2)
    }
}
#[doc = "Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky when written with value 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`wepraux::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wepraux::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WeprauxSpec;
impl crate::RegisterSpec for WeprauxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wepraux::R`](R) reader structure"]
impl crate::Readable for WeprauxSpec {}
#[doc = "`write(|w| ..)` method takes [`wepraux::W`](W) writer structure"]
impl crate::Writable for WeprauxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WEPRAUX to value 0x07"]
impl crate::Resettable for WeprauxSpec {
    const RESET_VALUE: u32 = 0x07;
}
