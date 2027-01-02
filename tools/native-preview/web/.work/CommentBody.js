import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock, renderSlot as _renderSlot, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = {
  class: "weft-comment-body weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const _hoisted_7 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "var(--weft-space-xs)",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_8 = ["aria-label"];
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const _hoisted_10 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-md)", "padding-top": "var(--weft-space-fine1)" }
};
const _hoisted_11 = ["aria-label"];
const _hoisted_12 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_13 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 600, color: "var(--weft-color-fgMuted)" }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const WeftNameWithMark = { name: "WeftNameWithMark", render: () => null };
const WeftRichText = { name: "WeftRichText", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "CommentBody",
  props: {
    authorId: { type: String, required: true },
    authorName: { type: String, required: true },
    authorPhotoUrl: { type: [String, null], required: false },
    age: { type: String, required: true },
    creatorLabel: { type: String, required: false, default: "" },
    edited: { type: Boolean, required: false, default: false },
    editedLabel: { type: String, required: false, default: "" },
    text: { type: String, required: false, default: "" },
    liked: { type: Boolean, required: false, default: false },
    likeCount: { type: String, required: false, default: "" },
    likeLabel: { type: String, required: true },
    replyLabel: { type: String, required: true },
    lead: { type: Boolean, required: false, default: true }
  },
  emits: ["profile", "edited", "like", "reply"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("profile")),
          "aria-label": props.authorName
        }, [
          _createVNode(WeftAvatar, {
            url: props.authorPhotoUrl,
            name: props.authorName,
            size: props.lead ? 36 : 30
          }, null, 8, ["url", "name", "size"])
        ], 8, _hoisted_2),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("div", _hoisted_4, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[1] || (_cache[1] = ($event) => emit("profile")),
              "aria-label": props.authorName
            }, [
              _createVNode(WeftNameWithMark, {
                accountId: props.authorId,
                text: props.authorName,
                tint: "var(--weft-color-fg)"
              }, null, 8, ["accountId", "text"])
            ], 8, _hoisted_5),
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.age), 1),
            !(props.creatorLabel.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_7, _toDisplayString(props.creatorLabel), 1)) : _createCommentVNode("v-if", true),
            props.edited ? (_openBlock(), _createElementBlock("button", {
              key: 1,
              class: "weft-button",
              type: "button",
              onClick: _cache[2] || (_cache[2] = ($event) => emit("edited")),
              "aria-label": props.editedLabel
            }, [
              _createElementVNode("span", _hoisted_9, _toDisplayString(props.editedLabel), 1)
            ], 8, _hoisted_8)) : _createCommentVNode("v-if", true)
          ]),
          !(props.text.length === 0) ? (_openBlock(), _createBlock(WeftRichText, {
            key: 0,
            content: props.text
          }, null, 8, ["content"])) : _createCommentVNode("v-if", true),
          _renderSlot(_ctx.$slots, "default"),
          _createElementVNode("div", _hoisted_10, [
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[3] || (_cache[3] = ($event) => emit("like")),
              "aria-label": props.likeLabel
            }, [
              _createElementVNode("div", _hoisted_12, [
                _createVNode(Icon, {
                  name: props.liked ? "heart-fill" : "heart",
                  tint: props.liked ? "var(--weft-color-coral)" : "var(--weft-color-fgMuted)",
                  size: 13
                }, null, 8, ["name", "tint"]),
                !(props.likeCount.length === 0) ? (_openBlock(), _createElementBlock("span", {
                  key: 0,
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: "var(--weft-type-caption)",
                    "font-weight": 600,
                    color: props.liked ? "var(--weft-color-coral)" : "var(--weft-color-fgMuted)"
                  })
                }, _toDisplayString(props.likeCount), 5)) : _createCommentVNode("v-if", true)
              ])
            ], 8, _hoisted_11),
            _createElementVNode("button", {
              class: "weft-button",
              type: "button",
              onClick: _cache[4] || (_cache[4] = ($event) => emit("reply"))
            }, [
              _createElementVNode("span", _hoisted_13, _toDisplayString(props.replyLabel), 1)
            ])
          ])
        ]),
        _cache[5] || (_cache[5] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
      ]);
    };
  }
});
