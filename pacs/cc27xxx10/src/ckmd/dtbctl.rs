#[doc = "Register `DTBCTL` reader"]
pub type R = crate::R<DtbctlSpec>;
#[doc = "Register `DTBCTL` writer"]
pub type W = crate::W<DtbctlSpec>;
#[doc = "Field `EN` reader - Enable DTB output"]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - Enable DTB output"]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Select clock to output on DTB\\[0\\]\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Clksel {
    #[doc = "18: HFOSC div by 2 clock"]
    HfoscDiv2 = 18,
    #[doc = "17: Select AFOSC after qualification"]
    Afosc = 17,
    #[doc = "15: Select LFXT"]
    Lfxt = 15,
    #[doc = "14: Select LFOSC"]
    Lfosc = 14,
    #[doc = "13: Select HFXT"]
    Hfxt = 13,
    #[doc = "12: Select HFXT divided by 8"]
    Hfxtby8 = 12,
    #[doc = "10: Select HFOSC after qualification"]
    Hfosc = 10,
    #[doc = "7: Select LFCLK (selected by LFCLKSEL.MAIN)"]
    Lfclk = 7,
    #[doc = "4: Select tracking loop reference clock"]
    Trackref = 4,
    #[doc = "2: Select CLKADC (48 MHz)"]
    Clkadc = 2,
    #[doc = "1: Select CLKSVT (48 MHz)"]
    Clksvt = 1,
    #[doc = "0: Select CLKULL (24 MHz during ACTIVE, 32kHz during STANDBY)"]
    Clkull = 0,
}
impl From<Clksel> for u8 {
    #[inline(always)]
    fn from(variant: Clksel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Clksel {
    type Ux = u8;
}
impl crate::IsEnum for Clksel {}
#[doc = "Field `CLKSEL` reader - Select clock to output on DTB\\[0\\]"]
pub type ClkselR = crate::FieldReader<Clksel>;
impl ClkselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Clksel> {
        match self.bits {
            18 => Some(Clksel::HfoscDiv2),
            17 => Some(Clksel::Afosc),
            15 => Some(Clksel::Lfxt),
            14 => Some(Clksel::Lfosc),
            13 => Some(Clksel::Hfxt),
            12 => Some(Clksel::Hfxtby8),
            10 => Some(Clksel::Hfosc),
            7 => Some(Clksel::Lfclk),
            4 => Some(Clksel::Trackref),
            2 => Some(Clksel::Clkadc),
            1 => Some(Clksel::Clksvt),
            0 => Some(Clksel::Clkull),
            _ => None,
        }
    }
    #[doc = "HFOSC div by 2 clock"]
    #[inline(always)]
    pub fn is_hfosc_div2(&self) -> bool {
        *self == Clksel::HfoscDiv2
    }
    #[doc = "Select AFOSC after qualification"]
    #[inline(always)]
    pub fn is_afosc(&self) -> bool {
        *self == Clksel::Afosc
    }
    #[doc = "Select LFXT"]
    #[inline(always)]
    pub fn is_lfxt(&self) -> bool {
        *self == Clksel::Lfxt
    }
    #[doc = "Select LFOSC"]
    #[inline(always)]
    pub fn is_lfosc(&self) -> bool {
        *self == Clksel::Lfosc
    }
    #[doc = "Select HFXT"]
    #[inline(always)]
    pub fn is_hfxt(&self) -> bool {
        *self == Clksel::Hfxt
    }
    #[doc = "Select HFXT divided by 8"]
    #[inline(always)]
    pub fn is_hfxtby8(&self) -> bool {
        *self == Clksel::Hfxtby8
    }
    #[doc = "Select HFOSC after qualification"]
    #[inline(always)]
    pub fn is_hfosc(&self) -> bool {
        *self == Clksel::Hfosc
    }
    #[doc = "Select LFCLK (selected by LFCLKSEL.MAIN)"]
    #[inline(always)]
    pub fn is_lfclk(&self) -> bool {
        *self == Clksel::Lfclk
    }
    #[doc = "Select tracking loop reference clock"]
    #[inline(always)]
    pub fn is_trackref(&self) -> bool {
        *self == Clksel::Trackref
    }
    #[doc = "Select CLKADC (48 MHz)"]
    #[inline(always)]
    pub fn is_clkadc(&self) -> bool {
        *self == Clksel::Clkadc
    }
    #[doc = "Select CLKSVT (48 MHz)"]
    #[inline(always)]
    pub fn is_clksvt(&self) -> bool {
        *self == Clksel::Clksvt
    }
    #[doc = "Select CLKULL (24 MHz during ACTIVE, 32kHz during STANDBY)"]
    #[inline(always)]
    pub fn is_clkull(&self) -> bool {
        *self == Clksel::Clkull
    }
}
#[doc = "Field `CLKSEL` writer - Select clock to output on DTB\\[0\\]"]
pub type ClkselW<'a, REG> = crate::FieldWriter<'a, REG, 5, Clksel>;
impl<'a, REG> ClkselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "HFOSC div by 2 clock"]
    #[inline(always)]
    pub fn hfosc_div2(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::HfoscDiv2)
    }
    #[doc = "Select AFOSC after qualification"]
    #[inline(always)]
    pub fn afosc(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Afosc)
    }
    #[doc = "Select LFXT"]
    #[inline(always)]
    pub fn lfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Lfxt)
    }
    #[doc = "Select LFOSC"]
    #[inline(always)]
    pub fn lfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Lfosc)
    }
    #[doc = "Select HFXT"]
    #[inline(always)]
    pub fn hfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Hfxt)
    }
    #[doc = "Select HFXT divided by 8"]
    #[inline(always)]
    pub fn hfxtby8(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Hfxtby8)
    }
    #[doc = "Select HFOSC after qualification"]
    #[inline(always)]
    pub fn hfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Hfosc)
    }
    #[doc = "Select LFCLK (selected by LFCLKSEL.MAIN)"]
    #[inline(always)]
    pub fn lfclk(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Lfclk)
    }
    #[doc = "Select tracking loop reference clock"]
    #[inline(always)]
    pub fn trackref(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Trackref)
    }
    #[doc = "Select CLKADC (48 MHz)"]
    #[inline(always)]
    pub fn clkadc(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Clkadc)
    }
    #[doc = "Select CLKSVT (48 MHz)"]
    #[inline(always)]
    pub fn clksvt(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Clksvt)
    }
    #[doc = "Select CLKULL (24 MHz during ACTIVE, 32kHz during STANDBY)"]
    #[inline(always)]
    pub fn clkull(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Clkull)
    }
}
#[doc = "Field `DSEL0` reader - Internal. Only to be used through TI provided API."]
pub type Dsel0R = crate::FieldReader;
#[doc = "Field `DSEL0` writer - Internal. Only to be used through TI provided API."]
pub type Dsel0W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DSEL1` reader - Internal. Only to be used through TI provided API."]
pub type Dsel1R = crate::FieldReader;
#[doc = "Field `DSEL1` writer - Internal. Only to be used through TI provided API."]
pub type Dsel1W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DSEL2` reader - Internal. Only to be used through TI provided API."]
pub type Dsel2R = crate::FieldReader;
#[doc = "Field `DSEL2` writer - Internal. Only to be used through TI provided API."]
pub type Dsel2W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 0 - Enable DTB output"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 3:7 - Select clock to output on DTB\\[0\\]"]
    #[inline(always)]
    pub fn clksel(&self) -> ClkselR {
        ClkselR::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsel0(&self) -> Dsel0R {
        Dsel0R::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 13:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsel1(&self) -> Dsel1R {
        Dsel1R::new(((self.bits >> 13) & 0x1f) as u8)
    }
    #[doc = "Bits 18:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsel2(&self) -> Dsel2R {
        Dsel2R::new(((self.bits >> 18) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Enable DTB output"]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<DtbctlSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bits 3:7 - Select clock to output on DTB\\[0\\]"]
    #[inline(always)]
    #[must_use]
    pub fn clksel(&mut self) -> ClkselW<DtbctlSpec> {
        ClkselW::new(self, 3)
    }
    #[doc = "Bits 8:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsel0(&mut self) -> Dsel0W<DtbctlSpec> {
        Dsel0W::new(self, 8)
    }
    #[doc = "Bits 13:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsel1(&mut self) -> Dsel1W<DtbctlSpec> {
        Dsel1W::new(self, 13)
    }
    #[doc = "Bits 18:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn dsel2(&mut self) -> Dsel2W<DtbctlSpec> {
        Dsel2W::new(self, 18)
    }
}
#[doc = "Digital test bus mux control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtbctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbctlSpec;
impl crate::RegisterSpec for DtbctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbctl::R`](R) reader structure"]
impl crate::Readable for DtbctlSpec {}
#[doc = "`write(|w| ..)` method takes [`dtbctl::W`](W) writer structure"]
impl crate::Writable for DtbctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTBCTL to value 0"]
impl crate::Resettable for DtbctlSpec {
    const RESET_VALUE: u32 = 0;
}
