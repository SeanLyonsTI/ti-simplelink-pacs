#[doc = "Register `ATSTREF` reader"]
pub type R = crate::R<AtstrefSpec>;
#[doc = "Register `ATSTREF` writer"]
pub type W = crate::W<AtstrefSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Mux {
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
impl From<Mux> for u32 {
    #[inline(always)]
    fn from(variant: Mux) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mux {
    type Ux = u32;
}
impl crate::IsEnum for Mux {}
#[doc = "Field `MUX` reader - Internal. Only to be used through TI provided API."]
pub type MuxR = crate::FieldReader<Mux>;
impl MuxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mux> {
        match self.bits {
            32768 => Some(Mux::IfadcAtb),
            16384 => Some(Mux::LdoVtest),
            8192 => Some(Mux::LdoItest),
            2048 => Some(Mux::PaPeakOutn),
            1024 => Some(Mux::PaPeakOutp),
            512 => Some(Mux::MixOutqn),
            256 => Some(Mux::MixOutqp),
            128 => Some(Mux::MixOutin),
            64 => Some(Mux::MixOutip),
            32 => Some(Mux::FeOutin2),
            16 => Some(Mux::FeOutip2),
            8 => Some(Mux::FeOutqn),
            4 => Some(Mux::FeOutqp),
            2 => Some(Mux::FeOutin),
            1 => Some(Mux::FeOutip),
            0 => Some(Mux::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ifadc_atb(&self) -> bool {
        *self == Mux::IfadcAtb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_vtest(&self) -> bool {
        *self == Mux::LdoVtest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_itest(&self) -> bool {
        *self == Mux::LdoItest
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pa_peak_outn(&self) -> bool {
        *self == Mux::PaPeakOutn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pa_peak_outp(&self) -> bool {
        *self == Mux::PaPeakOutp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outqn(&self) -> bool {
        *self == Mux::MixOutqn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outqp(&self) -> bool {
        *self == Mux::MixOutqp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outin(&self) -> bool {
        *self == Mux::MixOutin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mix_outip(&self) -> bool {
        *self == Mux::MixOutip
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outin_2(&self) -> bool {
        *self == Mux::FeOutin2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outip_2(&self) -> bool {
        *self == Mux::FeOutip2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outqn(&self) -> bool {
        *self == Mux::FeOutqn
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outqp(&self) -> bool {
        *self == Mux::FeOutqp
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outin(&self) -> bool {
        *self == Mux::FeOutin
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_outip(&self) -> bool {
        *self == Mux::FeOutip
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mux::Dis
    }
}
#[doc = "Field `MUX` writer - Internal. Only to be used through TI provided API."]
pub type MuxW<'a, REG> = crate::FieldWriter<'a, REG, 23, Mux>;
impl<'a, REG> MuxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u32>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifadc_atb(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::IfadcAtb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_vtest(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::LdoVtest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_itest(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::LdoItest)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa_peak_outn(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::PaPeakOutn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pa_peak_outp(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::PaPeakOutp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outqn(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::MixOutqn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outqp(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::MixOutqp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outin(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::MixOutin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mix_outip(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::MixOutip)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outin_2(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::FeOutin2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outip_2(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::FeOutip2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outqn(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::FeOutqn)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outqp(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::FeOutqp)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outin(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::FeOutin)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_outip(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::FeOutip)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mux::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Output2> for bool {
    #[inline(always)]
    fn from(variant: Output2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUTPUT2` reader - Internal. Only to be used through TI provided API."]
pub type Output2R = crate::BitReader<Output2>;
impl Output2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Output2 {
        match self.bits {
            true => Output2::En,
            false => Output2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Output2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Output2::Dis
    }
}
#[doc = "Field `OUTPUT2` writer - Internal. Only to be used through TI provided API."]
pub type Output2W<'a, REG> = crate::BitWriter<'a, REG, Output2>;
impl<'a, REG> Output2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Output2::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Output2::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Output1> for bool {
    #[inline(always)]
    fn from(variant: Output1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUTPUT1` reader - Internal. Only to be used through TI provided API."]
pub type Output1R = crate::BitReader<Output1>;
impl Output1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Output1 {
        match self.bits {
            true => Output1::En,
            false => Output1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Output1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Output1::Dis
    }
}
#[doc = "Field `OUTPUT1` writer - Internal. Only to be used through TI provided API."]
pub type Output1W<'a, REG> = crate::BitWriter<'a, REG, Output1>;
impl<'a, REG> Output1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Output1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Output1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bias {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bias> for bool {
    #[inline(always)]
    fn from(variant: Bias) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BIAS` reader - Internal. Only to be used through TI provided API."]
pub type BiasR = crate::BitReader<Bias>;
impl BiasR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bias {
        match self.bits {
            true => Bias::En,
            false => Bias::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bias::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bias::Dis
    }
}
#[doc = "Field `BIAS` writer - Internal. Only to be used through TI provided API."]
pub type BiasW<'a, REG> = crate::BitWriter<'a, REG, Bias>;
impl<'a, REG> BiasW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ireftrim {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Ones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ireftrim> for u8 {
    #[inline(always)]
    fn from(variant: Ireftrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ireftrim {
    type Ux = u8;
}
impl crate::IsEnum for Ireftrim {}
#[doc = "Field `IREFTRIM` reader - Internal. Only to be used through TI provided API."]
pub type IreftrimR = crate::FieldReader<Ireftrim>;
impl IreftrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ireftrim> {
        match self.bits {
            31 => Some(Ireftrim::Ones),
            0 => Some(Ireftrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ireftrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ireftrim::Zeros
    }
}
#[doc = "Field `IREFTRIM` writer - Internal. Only to be used through TI provided API."]
pub type IreftrimW<'a, REG> = crate::FieldWriter<'a, REG, 5, Ireftrim>;
impl<'a, REG> IreftrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ireftrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ireftrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vrefbpdis {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Bpdis = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bpen = 0,
}
impl From<Vrefbpdis> for bool {
    #[inline(always)]
    fn from(variant: Vrefbpdis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VREFBPDIS` reader - Internal. Only to be used through TI provided API."]
pub type VrefbpdisR = crate::BitReader<Vrefbpdis>;
impl VrefbpdisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Vrefbpdis {
        match self.bits {
            true => Vrefbpdis::Bpdis,
            false => Vrefbpdis::Bpen,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bpdis(&self) -> bool {
        *self == Vrefbpdis::Bpdis
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bpen(&self) -> bool {
        *self == Vrefbpdis::Bpen
    }
}
#[doc = "Field `VREFBPDIS` writer - Internal. Only to be used through TI provided API."]
pub type VrefbpdisW<'a, REG> = crate::BitWriter<'a, REG, Vrefbpdis>;
impl<'a, REG> VrefbpdisW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bpdis(self) -> &'a mut crate::W<REG> {
        self.variant(Vrefbpdis::Bpdis)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bpen(self) -> &'a mut crate::W<REG> {
        self.variant(Vrefbpdis::Bpen)
    }
}
impl R {
    #[doc = "Bits 0:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mux(&self) -> MuxR {
        MuxR::new(self.bits & 0x007f_ffff)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn output2(&self) -> Output2R {
        Output2R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn output1(&self) -> Output1R {
        Output1R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bias(&self) -> BiasR {
        BiasR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ireftrim(&self) -> IreftrimR {
        IreftrimR::new(((self.bits >> 26) & 0x1f) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vrefbpdis(&self) -> VrefbpdisR {
        VrefbpdisR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mux(&mut self) -> MuxW<AtstrefSpec> {
        MuxW::new(self, 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn output2(&mut self) -> Output2W<AtstrefSpec> {
        Output2W::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn output1(&mut self) -> Output1W<AtstrefSpec> {
        Output1W::new(self, 24)
    }
    #[doc = "Bit 25 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bias(&mut self) -> BiasW<AtstrefSpec> {
        BiasW::new(self, 25)
    }
    #[doc = "Bits 26:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ireftrim(&mut self) -> IreftrimW<AtstrefSpec> {
        IreftrimW::new(self, 26)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vrefbpdis(&mut self) -> VrefbpdisW<AtstrefSpec> {
        VrefbpdisW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atstref::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atstref::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AtstrefSpec;
impl crate::RegisterSpec for AtstrefSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`atstref::R`](R) reader structure"]
impl crate::Readable for AtstrefSpec {}
#[doc = "`write(|w| ..)` method takes [`atstref::W`](W) writer structure"]
impl crate::Writable for AtstrefSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ATSTREF to value 0"]
impl crate::Resettable for AtstrefSpec {
    const RESET_VALUE: u32 = 0;
}
