import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = { class: "weft-call-banner weft-zstack" };
const _hoisted_2 = ["aria-label"];
import CallBannerFace from "./CallBannerFace.js";
export default _defineComponent({
  __name: "CallBanner",
  props: {
    shape: { type: String, required: true },
    video: { type: Boolean, required: true },
    label: { type: String, required: true },
    status: { type: [String, null], required: false },
    hint: { type: [String, null], required: false },
    faces: { type: Array, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.shape !== "ended" ? (_openBlock(), _createElementBlock("button", {
          key: 0,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
          "aria-label": props.label
        }, [
          _createVNode(CallBannerFace, {
            shape: props.shape,
            video: props.video,
            label: props.label,
            status: props.status,
            hint: props.hint,
            faces: props.faces
          }, null, 8, ["shape", "video", "label", "status", "hint", "faces"])
        ], 8, _hoisted_2)) : (_openBlock(), _createBlock(CallBannerFace, {
          key: 1,
          shape: props.shape,
          video: props.video,
          label: props.label,
          status: props.status,
          hint: props.hint,
          faces: props.faces
        }, null, 8, ["shape", "video", "label", "status", "hint", "faces"]))
      ]);
    };
  }
});
