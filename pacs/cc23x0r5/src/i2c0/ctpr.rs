#[doc = "Register `CTPR` reader"]
pub type R = crate::R<CtprSpec>;
#[doc = "Register `CTPR` writer"]
pub type W = crate::W<CtprSpec>;
#[doc = "Field `TPR` reader - SCL clock period This field specifies the period of the SCL clock. SCL_PRD = 2*(1+TPR)*(SCL_LP + SCL_HP)*CLK_PRD, where: SCL_PRD is the SCL line period (I2C clock). TPR is the timer period register value (range of 1 to 127) SCL_LP is the SCL low period (fixed at 6). SCL_HP is the SCL high period (fixed at 4). CLK_PRD is the CLKSVT period in ns."]
pub type TprR = crate::FieldReader;
#[doc = "Field `TPR` writer - SCL clock period This field specifies the period of the SCL clock. SCL_PRD = 2*(1+TPR)*(SCL_LP + SCL_HP)*CLK_PRD, where: SCL_PRD is the SCL line period (I2C clock). TPR is the timer period register value (range of 1 to 127) SCL_LP is the SCL low period (fixed at 6). SCL_HP is the SCL high period (fixed at 4). CLK_PRD is the CLKSVT period in ns."]
pub type TprW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `TPR_7` reader - Must be set to 0 to set CTPR.TPR. If set to 1, a write to CTPR.TPR will be ignored."]
pub type Tpr7R = crate::BitReader;
#[doc = "Field `TPR_7` writer - Must be set to 0 to set CTPR.TPR. If set to 1, a write to CTPR.TPR will be ignored."]
pub type Tpr7W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - SCL clock period This field specifies the period of the SCL clock. SCL_PRD = 2*(1+TPR)*(SCL_LP + SCL_HP)*CLK_PRD, where: SCL_PRD is the SCL line period (I2C clock). TPR is the timer period register value (range of 1 to 127) SCL_LP is the SCL low period (fixed at 6). SCL_HP is the SCL high period (fixed at 4). CLK_PRD is the CLKSVT period in ns."]
    #[inline(always)]
    pub fn tpr(&self) -> TprR {
        TprR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - Must be set to 0 to set CTPR.TPR. If set to 1, a write to CTPR.TPR will be ignored."]
    #[inline(always)]
    pub fn tpr_7(&self) -> Tpr7R {
        Tpr7R::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - SCL clock period This field specifies the period of the SCL clock. SCL_PRD = 2*(1+TPR)*(SCL_LP + SCL_HP)*CLK_PRD, where: SCL_PRD is the SCL line period (I2C clock). TPR is the timer period register value (range of 1 to 127) SCL_LP is the SCL low period (fixed at 6). SCL_HP is the SCL high period (fixed at 4). CLK_PRD is the CLKSVT period in ns."]
    #[inline(always)]
    #[must_use]
    pub fn tpr(&mut self) -> TprW<CtprSpec> {
        TprW::new(self, 0)
    }
    #[doc = "Bit 7 - Must be set to 0 to set CTPR.TPR. If set to 1, a write to CTPR.TPR will be ignored."]
    #[inline(always)]
    #[must_use]
    pub fn tpr_7(&mut self) -> Tpr7W<CtprSpec> {
        Tpr7W::new(self, 7)
    }
}
#[doc = "Controller timer period This register specifies the period of the SCL clock.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctpr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctpr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtprSpec;
impl crate::RegisterSpec for CtprSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctpr::R`](R) reader structure"]
impl crate::Readable for CtprSpec {}
#[doc = "`write(|w| ..)` method takes [`ctpr::W`](W) writer structure"]
impl crate::Writable for CtprSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTPR to value 0x01"]
impl crate::Resettable for CtprSpec {
    const RESET_VALUE: u32 = 0x01;
}
