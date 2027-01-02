import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-call-banner-face weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-sm)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)" }
};
const _hoisted_3 = {
  key: 1,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)" }
};
const _hoisted_4 = {
  key: 3,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", opacity: 0.75 }
};
import CallPulse from "./CallPulse.js";
const FacePile = { name: "FacePile", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "CallBannerFace",
  props: {
    shape: { type: String, required: true },
    video: { type: Boolean, required: true },
    label: { type: String, required: true },
    status: { type: [String, null], required: false },
    hint: { type: [String, null], required: false },
    faces: { type: Array, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.shape !== "ended" ? (_openBlock(), _createBlock(CallPulse, { key: 0 })) : _createCommentVNode("v-if", true),
        _createVNode(Icon, {
          name: props.shape === "ended" ? "phone-down" : props.video ? "video" : "phone",
          size: 13
        }, null, 8, ["name"]),
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.label), 1),
        props.status !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.status ?? ""), 1)) : _createCommentVNode("v-if", true),
        !(props.faces.length === 0) ? (_openBlock(), _createBlock(FacePile, {
          key: 2,
          urls: props.faces
        }, null, 8, ["urls"])) : _createCommentVNode("v-if", true),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        props.hint !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.hint ?? ""), 1)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
