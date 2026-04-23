#[doc = "Register `ATSTREFL` reader"]
pub type R = crate::R<AtstreflSpec>;
#[doc = "Register `ATSTREFL` writer"]
pub type W = crate::W<AtstreflSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Muxlsb {
    #[doc = "32768: Internal. Only to be used through TI provided API."]
    IfadcAtb = 32768,
    #[doc = "16384: Internal. Only to be used through TI provided API."]
    LdoVtest = 16384,
    #[doc = "8192: Internal. Only to be used through TI provided API."]
    LdoItest = 8192,
    #[doc = "2048: Internal. Only to be used through TI provided API."]
    PaPeakOutn = 2048,
    #[doc = "1024: Internal. Only to be used through TI provided API."]
    PaPeakOutp = 1024,
    #[doc = "512: Internal. Only to be used through TI provided API."]
    MixOutqn = 512,
    #[doc = "256: Internal. Only to be used through TI provided API."]
    MixOutqp = 256,
    #[doc = "128: Internal. Only to be used through TI provided API."]
    MixOutin = 128,
    #[doc = "64: Internal. Only to be used through TI provided API."]
    MixOutip = 64,
    #[doc = "32: Internal. Only to be used through TI provided API."]
    FeOutin2 = 32,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    FeOutip2 = 16,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    FeOutqn = 8,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    FeOutqp = 4,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    FeOutin = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    FeOutip = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Muxlsb> for u16 {
    #[inline(always)]
    fn from(variant: Muxlsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Muxlsb {
    type Ux = u16;
}
impl crate::IsEnum for Muxlsb {}
#[doc = "Field `MUXLSB` reader - Internal. Only to be used through TI provided API."]
pub type MuxlsbR = crate::FieldReader<Muxlsb>;
impl MuxlsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Muxlsb> {
        match self.bits {
            32768 => Some(Muxlsb::IfadcAtb),
            16384 => Some(Muxlsb::LdoVtest),
            8192 => Some(Muxlsb::LdoItest),
            2048 => Some(Muxlsb::PaPeakOutn),
            1024 => Some(Muxlsb::PaPeakOutp),
            512 => Some(Muxlsb::MixOutqn),
            256 => Some(Muxlsb::MixOutqp),
            128 => Some(Muxlsb::MixOutin),
            64 => Some(Muxlsb::MixOutip),
            32 => Some(Muxlsb::FeOutin2),
            16 => Some(Muxlsb::FeOutip2),
            8 => Some(Muxlsb::FeOutqn),
            4 => Some(Muxlsb::FeOutqp),
            2 => Some(Muxlsb::FeOutin),
            1 => Some(Muxlsb::FeOutip),
            0 => Some(Muxlsb::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ifadc_atb(&self) -> bool {
        *self == Muxlsb::IfadcAtb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_vtest(&self) -> bool {
        *self == Muxlsb::LdoVtest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_itest(&self) -> bool {
        *self == Muxlsb::LdoItest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pa_peak_outn(&self) -> bool {
        *self == Muxlsb::PaPeakOutn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pa_peak_outp(&self) -> bool {
        *self == Muxlsb::PaPeakOutp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outqn(&self) -> bool {
        *self == Muxlsb::MixOutqn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outqp(&self) -> bool {
        *self == Muxlsb::MixOutqp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outin(&self) -> bool {
        *self == Muxlsb::MixOutin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outip(&self) -> bool {
        *self == Muxlsb::MixOutip
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outin_2(&self) -> bool {
        *self == Muxlsb::FeOutin2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outip_2(&self) -> bool {
        *self == Muxlsb::FeOutip2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outqn(&self) -> bool {
        *self == Muxlsb::FeOutqn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outqp(&self) -> bool {
        *self == Muxlsb::FeOutqp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outin(&self) -> bool {
        *self == Muxlsb::FeOutin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outip(&self) -> bool {
        *self == Muxlsb::FeOutip
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Muxlsb::Dis
    }
}
#[doc = "Field `MUXLSB` writer - Internal. Only to be used through TI provided API."]
pub type MuxlsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Muxlsb>;
impl<'a, REG> MuxlsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifadc_atb(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::IfadcAtb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_vtest(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::LdoVtest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_itest(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::LdoItest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa_peak_outn(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::PaPeakOutn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa_peak_outp(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::PaPeakOutp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outqn(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::MixOutqn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outqp(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::MixOutqp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outin(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::MixOutin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outip(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::MixOutip)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outin_2(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::FeOutin2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outip_2(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::FeOutip2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outqn(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::FeOutqn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outqp(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::FeOutqp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outin(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::FeOutin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outip(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::FeOutip)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Muxlsb::Dis)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn muxlsb(&self) -> MuxlsbR {
        MuxlsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn muxlsb(&mut self) -> MuxlsbW<AtstreflSpec> {
        MuxlsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atstrefl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atstrefl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AtstreflSpec;
impl crate::RegisterSpec for AtstreflSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`atstrefl::R`](R) reader structure"]
impl crate::Readable for AtstreflSpec {}
#[doc = "`write(|w| ..)` method takes [`atstrefl::W`](W) writer structure"]
impl crate::Writable for AtstreflSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ATSTREFL to value 0"]
impl crate::Resettable for AtstreflSpec {
    const RESET_VALUE: u32 = 0;
}
