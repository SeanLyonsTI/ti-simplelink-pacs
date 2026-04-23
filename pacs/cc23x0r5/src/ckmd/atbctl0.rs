#[doc = "Register `ATBCTL0` reader"]
pub type R = crate::R<Atbctl0Spec>;
#[doc = "Register `ATBCTL0` writer"]
pub type W = crate::W<Atbctl0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Sel {
    #[doc = "458752: Internal. Only to be used through TI provided API."]
    Lfxttestclk = 458752,
    #[doc = "327680: Internal. Only to be used through TI provided API."]
    Lfosctestclk = 327680,
    #[doc = "196608: Internal. Only to be used through TI provided API."]
    Hfxttestclk = 196608,
    #[doc = "65536: Internal. Only to be used through TI provided API."]
    Hfosctestclk = 65536,
    #[doc = "4096: Internal. Only to be used through TI provided API."]
    Lfmonvtest = 4096,
    #[doc = "2048: Internal. Only to be used through TI provided API."]
    Lfoscvddl = 2048,
    #[doc = "1024: Internal. Only to be used through TI provided API."]
    Hfoscibias = 1024,
    #[doc = "512: Internal. Only to be used through TI provided API."]
    Hfoscvddl = 512,
    #[doc = "256: Internal. Only to be used through TI provided API."]
    Hfoscvref = 256,
    #[doc = "128: Internal. Only to be used through TI provided API."]
    Nabiasitest = 128,
    #[doc = "64: Internal. Only to be used through TI provided API."]
    Adcdacout = 64,
    #[doc = "32: Internal. Only to be used through TI provided API."]
    Adccompin = 32,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    Adccompout = 16,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Lfxtana = 8,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Ldoitest = 4,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Vddckm = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Hfxtana = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Sel> for u32 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u32;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - Internal. Only to be used through TI provided API."]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Sel> {
        match self.bits {
            458752 => Some(Sel::Lfxttestclk),
            327680 => Some(Sel::Lfosctestclk),
            196608 => Some(Sel::Hfxttestclk),
            65536 => Some(Sel::Hfosctestclk),
            4096 => Some(Sel::Lfmonvtest),
            2048 => Some(Sel::Lfoscvddl),
            1024 => Some(Sel::Hfoscibias),
            512 => Some(Sel::Hfoscvddl),
            256 => Some(Sel::Hfoscvref),
            128 => Some(Sel::Nabiasitest),
            64 => Some(Sel::Adcdacout),
            32 => Some(Sel::Adccompin),
            16 => Some(Sel::Adccompout),
            8 => Some(Sel::Lfxtana),
            4 => Some(Sel::Ldoitest),
            2 => Some(Sel::Vddckm),
            1 => Some(Sel::Hfxtana),
            0 => Some(Sel::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfxttestclk(&self) -> bool {
        *self == Sel::Lfxttestclk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfosctestclk(&self) -> bool {
        *self == Sel::Lfosctestclk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfxttestclk(&self) -> bool {
        *self == Sel::Hfxttestclk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfosctestclk(&self) -> bool {
        *self == Sel::Hfosctestclk
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfmonvtest(&self) -> bool {
        *self == Sel::Lfmonvtest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfoscvddl(&self) -> bool {
        *self == Sel::Lfoscvddl
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfoscibias(&self) -> bool {
        *self == Sel::Hfoscibias
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfoscvddl(&self) -> bool {
        *self == Sel::Hfoscvddl
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfoscvref(&self) -> bool {
        *self == Sel::Hfoscvref
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nabiasitest(&self) -> bool {
        *self == Sel::Nabiasitest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_adcdacout(&self) -> bool {
        *self == Sel::Adcdacout
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_adccompin(&self) -> bool {
        *self == Sel::Adccompin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_adccompout(&self) -> bool {
        *self == Sel::Adccompout
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfxtana(&self) -> bool {
        *self == Sel::Lfxtana
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldoitest(&self) -> bool {
        *self == Sel::Ldoitest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vddckm(&self) -> bool {
        *self == Sel::Vddckm
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfxtana(&self) -> bool {
        *self == Sel::Hfxtana
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Sel::Off
    }
}
#[doc = "Field `SEL` writer - Internal. Only to be used through TI provided API."]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 19, Sel>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfxttestclk(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Lfxttestclk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfosctestclk(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Lfosctestclk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxttestclk(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Hfxttestclk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosctestclk(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Hfosctestclk)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfmonvtest(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Lfmonvtest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfoscvddl(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Lfoscvddl)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfoscibias(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Hfoscibias)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfoscvddl(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Hfoscvddl)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfoscvref(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Hfoscvref)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nabiasitest(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Nabiasitest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adcdacout(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Adcdacout)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adccompin(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Adccompin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn adccompout(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Adccompout)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfxtana(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Lfxtana)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldoitest(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Ldoitest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vddckm(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Vddckm)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxtana(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Hfxtana)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Off)
    }
}
impl R {
    #[doc = "Bits 0:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new(self.bits & 0x0007_ffff)
    }
}
impl W {
    #[doc = "Bits 0:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<Atbctl0Spec> {
        SelW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atbctl0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atbctl0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Atbctl0Spec;
impl crate::RegisterSpec for Atbctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`atbctl0::R`](R) reader structure"]
impl crate::Readable for Atbctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`atbctl0::W`](W) writer structure"]
impl crate::Writable for Atbctl0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ATBCTL0 to value 0"]
impl crate::Resettable for Atbctl0Spec {
    const RESET_VALUE: u32 = 0;
}
