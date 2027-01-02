import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot, Fragment as _Fragment } from "vue";
const _hoisted_1 = {
  class: "weft-stage-invite-card weft-vstack",
  style: { gap: "var(--weft-space-sm)", padding: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 2
  }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = {
  key: 0,
  class: "weft-zstack",
  style: {
    "align-items": "flex-end",
    height: "180px",
    flex: "none",
    width: "100%",
    background: "var(--weft-color-ink)",
    "border-radius": "var(--weft-radius-md)"
  }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", padding: "var(--weft-space-xs)" }
};
const _hoisted_7 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_8 = ["aria-label"];
const _hoisted_9 = {
  class: "weft-zstack",
  style: {
    "padding-inline": "var(--weft-space-fine22)",
    height: "44px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
import GlassControl from "./GlassControl.js";
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "StageInviteCard",
  props: {
    host: { type: String, required: true },
    invitation: { type: String, required: true },
    countdown: { type: String, required: false, default: "" },
    countdownLabel: { type: String, required: false, default: "" },
    muted: { type: Boolean, required: false, default: false },
    muteLabel: { type: String, required: true },
    cameraOff: { type: Boolean, required: false, default: false },
    cameraLabel: { type: String, required: true },
    declineLabel: { type: String, required: true },
    acceptLabel: { type: String, required: true },
    hasPicture: { type: Boolean, required: false, default: false }
  },
  emits: ["mute", "camera", "decline", "accept"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(WeftPersonFace, {
            name: props.host
          }, null, 8, ["name"]),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.invitation), 1),
          _cache[6] || (_cache[6] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          !(props.countdown.length === 0) ? (_openBlock(), _createElementBlock("span", {
            key: 0,
            class: "weft-text",
            style: { font: "var(--weft-type-callout)", "font-weight": 800, color: "var(--weft-color-onMediaMuted)" },
            "aria-label": props.countdownLabel
          }, _toDisplayString(props.countdown), 9, _hoisted_4)) : _createCommentVNode("v-if", true)
        ]),
        props.hasPicture ? (_openBlock(), _createElementBlock("div", _hoisted_5, [
          _renderSlot(_ctx.$slots, "default"),
          _createElementVNode("div", _hoisted_6, [
            _createVNode(GlassControl, {
              mark: props.muted ? "mic-off" : "mic",
              label: props.muteLabel,
              off: props.muted,
              onTap: _cache[0] || (_cache[0] = ($event) => emit("mute"))
            }, null, 8, ["mark", "label", "off"]),
            _createVNode(GlassControl, {
              mark: props.cameraOff ? "video-off" : "video",
              label: props.cameraLabel,
              off: props.cameraOff,
              onTap: _cache[1] || (_cache[1] = ($event) => emit("camera"))
            }, null, 8, ["mark", "label", "off"])
          ])
        ])) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_7, [
          !props.hasPicture ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
            _createVNode(GlassControl, {
              mark: props.muted ? "mic-off" : "mic",
              label: props.muteLabel,
              off: props.muted,
              onTap: _cache[2] || (_cache[2] = ($event) => emit("mute"))
            }, null, 8, ["mark", "label", "off"]),
            _createVNode(GlassControl, {
              mark: props.cameraOff ? "video-off" : "video",
              label: props.cameraLabel,
              off: props.cameraOff,
              onTap: _cache[3] || (_cache[3] = ($event) => emit("camera"))
            }, null, 8, ["mark", "label", "off"])
          ], 64)) : _createCommentVNode("v-if", true),
          _cache[7] || (_cache[7] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createVNode(GlassControl, {
            mark: "x",
            label: props.declineLabel,
            onTap: _cache[4] || (_cache[4] = ($event) => emit("decline"))
          }, null, 8, ["label"]),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[5] || (_cache[5] = ($event) => emit("accept")),
            "aria-label": props.acceptLabel
          }, [
            _createElementVNode("div", _hoisted_9, [
              _createVNode(Icon, {
                name: "check",
                tint: "var(--weft-color-onAccent)",
                size: 13
              })
            ])
          ], 8, _hoisted_8)
        ])
      ]);
    };
  }
});
