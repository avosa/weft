import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, unref as _unref, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = ["aria-label"];
import CameraRing from "./CameraRing.js";
import NameFace from "./NameFace.js";
const WeftNightGround = { name: "WeftNightGround", render: () => null };
import { useWeftStillPreferred } from "./weft-width.ts";
export default _defineComponent({
  __name: "CameraOff",
  props: {
    name: { type: String, required: true },
    said: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    speaking: { type: Boolean, required: false, default: false },
    muted: { type: Boolean, required: false, default: false },
    side: { type: Number, required: false, default: 160 },
    discShare: { type: Number, required: false, default: 0.34 }
  },
  setup(__props) {
    const props = __props;
    const weftStillPreferred = useWeftStillPreferred();
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-camera-off weft-zstack",
        style: { width: "100%", height: "100%" },
        "aria-label": props.said
      }, [
        _createVNode(WeftNightGround),
        !props.muted && !_unref(weftStillPreferred) ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
          _createVNode(CameraRing, {
            across: props.side * props.discShare,
            speaking: props.speaking,
            share: 0
          }, null, 8, ["across", "speaking"]),
          _createVNode(CameraRing, {
            across: props.side * props.discShare,
            speaking: props.speaking,
            share: 0.33
          }, null, 8, ["across", "speaking"]),
          _createVNode(CameraRing, {
            across: props.side * props.discShare,
            speaking: props.speaking,
            share: 0.66
          }, null, 8, ["across", "speaking"])
        ], 64)) : _createCommentVNode("v-if", true),
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            "border-radius": "var(--weft-radius-pill)",
            border: `${2}px solid ${props.speaking ? "var(--weft-color-lime)" : "var(--weft-color-clear)"}`,
            "box-shadow": "0 0px 10px var(--weft-color-cast)"
          })
        }, [
          _createVNode(NameFace, {
            url: props.photoUrl,
            name: props.name,
            size: props.side * props.discShare
          }, null, 8, ["url", "name", "size"])
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
