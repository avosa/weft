import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderList as _renderList, Fragment as _Fragment, normalizeStyle as _normalizeStyle, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = ["disabled", "aria-disabled", "aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-hstack",
  style: {
    width: "44px",
    flex: "none",
    height: "44px",
    background: "var(--weft-color-irisWash)",
    "border-radius": "var(--weft-radius-md)",
    "justify-content": "center"
  },
  "aria-hidden": "true"
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_5 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_6 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-micro)",
    color: "var(--weft-color-fgMuted)",
    padding: "var(--weft-space-xxs)",
    background: "var(--weft-color-elevated)",
    "border-radius": "var(--weft-radius-sm)"
  }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgSubtle)",
    "--weft-line-limit": 1
  }
};
const _hoisted_8 = {
  key: 0,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_9 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgMuted)",
    "--weft-line-limit": 1
  }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const WeftNameWithMark = { name: "WeftNameWithMark", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "AccountRow",
  props: {
    id: { type: String, required: true },
    name: { type: String, required: true },
    handle: { type: String, required: true },
    detail: { type: [String, null], required: false },
    shares: { type: Array, required: false, default: () => [] },
    photoUrl: { type: [String, null], required: false },
    followsYou: { type: Boolean, required: false, default: false },
    followsYouWord: { type: String, required: false, default: "" },
    group: { type: Boolean, required: false, default: false },
    chosen: { type: Boolean, required: false, default: false },
    held: { type: Boolean, required: false, default: false }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-account-row weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-sm)",
          padding: "var(--weft-space-xs)",
          background: props.chosen ? "var(--weft-color-irisWash)" : "var(--weft-color-clear)",
          "border-radius": "var(--weft-radius-md)",
          opacity: props.held ? 0.5 : 1,
          width: "100%",
          "justify-content": "center"
        })
      }, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
          disabled: props.held,
          "aria-disabled": props.held,
          style: _normalizeStyle({ "pointer-events": props.held ? "none" : "auto", flex: "1 1 0%", "min-width": "0" }),
          "aria-label": props.name
        }, [
          _createElementVNode("div", _hoisted_2, [
            props.group ? (_openBlock(), _createElementBlock("div", _hoisted_3, [
              _createVNode(Icon, {
                name: "users",
                tint: "var(--weft-color-irisDeep)"
              })
            ])) : (_openBlock(), _createBlock(WeftAvatar, {
              key: 1,
              url: props.photoUrl,
              name: props.name,
              size: 44
            }, null, 8, ["url", "name"])),
            _createElementVNode("div", _hoisted_4, [
              _createElementVNode("div", _hoisted_5, [
                _createVNode(WeftNameWithMark, {
                  accountId: props.id,
                  text: props.name
                }, null, 8, ["accountId", "text"]),
                props.followsYou ? (_openBlock(), _createElementBlock("span", _hoisted_6, _toDisplayString(props.followsYouWord), 1)) : _createCommentVNode("v-if", true)
              ]),
              _createElementVNode("span", _hoisted_7, _toDisplayString(props.handle), 1),
              !(props.shares.length === 0) ? (_openBlock(), _createElementBlock("div", _hoisted_8, [
                (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.shares, (share) => {
                  return _openBlock(), _createElementBlock("span", {
                    key: share,
                    class: "weft-text",
                    style: {
                      font: "var(--weft-type-micro)",
                      color: "var(--weft-color-irisDeep)",
                      padding: "var(--weft-space-xxs)",
                      background: "var(--weft-color-accentSubtle)",
                      "border-radius": "var(--weft-radius-sm)"
                    }
                  }, _toDisplayString(share), 1);
                }), 128))
              ])) : props.detail !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_9, _toDisplayString(props.detail ?? ""), 1)) : _createCommentVNode("v-if", true)
            ]),
            _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
          ])
        ], 12, _hoisted_1),
        _renderSlot(_ctx.$slots, "action")
      ], 4);
    };
  }
});
