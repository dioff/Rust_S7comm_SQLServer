// 等待 Tauri API 加载
let invoke;
let ElMessage;

// 全局变量存储用户角色
window.currentUserRole = null;

// 初始化
document.addEventListener('DOMContentLoaded', async () => {
    console.log('DOM加载完成');

    // 等待 Tauri API 加载
    while (!window.__TAURI__) {
        console.log('等待 Tauri API...');
        await new Promise(resolve => setTimeout(resolve, 100));
    }

    // 获取 invoke 函数
    if (window.__TAURI__?.core?.invoke) {
        invoke = window.__TAURI__.core.invoke;
        console.log('Tauri API 加载成功');
    } else if (window.__TAURI__?.tauri?.invoke) {
        invoke = window.__TAURI__.tauri.invoke;
        console.log('Tauri API 加载成功 (旧版)');
    } else {
        console.error('无法找到 Tauri invoke 函数');
        showMessage('应用初始化失败，请重启应用', 'error');
        return;
    }

    // 获取 Element Plus 消息组件
    if (window.ElementPlus) {
        ElMessage = window.ElementPlus.ElMessage;
    }

    // 页面元素
    window.loginPage = document.getElementById('login-page');
    window.mainPage = document.getElementById('main-page');
    window.configPage = document.getElementById('config-page');

    // 状态更新定时器
    window.statusUpdateTimer = null;

    // 心跳翻转定时器
    window.heartbeatTimer = null;

    // 心跳超时检查定时器
    window.heartbeatCheckTimer = null;

    // 断开连接的PLC ID列表
    window.disconnectedPlcs = new Set();

    checkLoginStatus();
    setupEventListeners();
});

// 显示消息提示
function showMessage(message, type = 'info') {
    if (ElMessage) {
        ElMessage({
            message: message,
            type: type,
            duration: 3000,
            showClose: true,
            customClass: 'custom-message'
        });
    } else {
        alert(message);
    }
}

// 显示确认对话框
function showConfirm(message) {
    return confirm(message);
}

// 检查登录状态
async function checkLoginStatus() {
    try {
        const isLoggedIn = await invoke('check_login');
        if (isLoggedIn) {
            // 获取用户角色
            const role = await invoke('get_user_role');
            window.currentUserRole = role;
            showMainPage();
        } else {
            window.currentUserRole = null;
            showLoginPage();
        }
    } catch (error) {
        console.error('检查登录状态失败:', error);
        window.currentUserRole = null;
        showLoginPage();
    }
}

// 设置事件监听器
function setupEventListeners() {
    // 登录
    document.getElementById('login-btn').addEventListener('click', handleLogin);
    document.getElementById('password').addEventListener('keypress', (e) => {
        if (e.key === 'Enter') handleLogin();
    });

    // 退出登录
    document.getElementById('logout-btn').addEventListener('click', handleLogout);

    // 配置按钮
    document.getElementById('config-btn').addEventListener('click', showConfigPage);
    document.getElementById('back-btn').addEventListener('click', showMainPage);

    // 配置页标签切换
    document.querySelectorAll('.tab-btn').forEach(btn => {
        btn.addEventListener('click', () => switchTab(btn.dataset.tab));
    });

    // PLC配置
    document.getElementById('add-plc-btn').addEventListener('click', () => showPlcDialog());
    document.getElementById('save-plc-btn').addEventListener('click', savePlcConfig);
    document.getElementById('test-plc-btn').addEventListener('click', testPlcConnection);

    // SQL Server配置
    document.getElementById('add-sqlserver-btn').addEventListener('click', () => showSqlServerDialog());
    document.getElementById('save-sqlserver-btn').addEventListener('click', saveSqlServerConfig);
    document.getElementById('test-sqlserver-btn').addEventListener('click', testSqlServerConnection);

    // 修改密码
    document.getElementById('change-password-btn').addEventListener('click', handleChangePassword);

    // 分页控制
    const pageSizeSelect = document.getElementById('page-size-select');
    if (pageSizeSelect) {
        pageSizeSelect.addEventListener('change', onPageSizeChange);
    }

    // 业务类型切换
    const businessTypeSelect = document.getElementById('business-type-select');
    if (businessTypeSelect) {
        businessTypeSelect.addEventListener('change', onBusinessTypeChange);
    }

    // PLC业务类型选择变化
    const plcBusinessTypeSelect = document.getElementById('plc-business-type');
    if (plcBusinessTypeSelect) {
        plcBusinessTypeSelect.addEventListener('change', onPlcBusinessTypeChange);
    }

    // PLC布线业务中is_barcode_sender复选框变化
    const plcIsBarcodeSender = document.getElementById('plc-is-barcode-sender');
    if (plcIsBarcodeSender) {
        plcIsBarcodeSender.addEventListener('change', onIsBarcodeSenderChange);
    }

    // 模态对话框关闭
    document.querySelectorAll('.close, .cancel-btn').forEach(el => {
        el.addEventListener('click', closeAllModals);
    });

    // 点击模态对话框外部关闭
    window.addEventListener('click', (e) => {
        if (e.target.classList.contains('modal')) {
            closeAllModals();
        }
    });
}

// 登录处理
async function handleLogin() {
    console.log('handleLogin 被调用');
    const username = document.getElementById('username').value;
    const password = document.getElementById('password').value;
    const errorEl = document.getElementById('login-error');

    console.log('用户名:', username, '密码长度:', password.length);

    if (!username || !password) {
        errorEl.textContent = '请输入用户名和密码';
        return;
    }

    try {
        console.log('调用 invoke login...');
        const response = await invoke('login', {
            request: { username, password }
        });

        console.log('登录响应:', response);

        if (response.success) {
            errorEl.textContent = '';
            // 保存用户角色
            window.currentUserRole = response.role;
            showMainPage();
        } else {
            errorEl.textContent = response.message;
        }
    } catch (error) {
        console.error('登录错误:', error);
        errorEl.textContent = '登录失败: ' + error;
    }
}

// 退出登录
async function handleLogout() {
    try {
        await invoke('logout');
        window.currentUserRole = null;
        showLoginPage();
    } catch (error) {
        console.error('退出登录失败:', error);
    }
}

// 显示登录页面
function showLoginPage() {
    loginPage.classList.add('active');
    mainPage.classList.remove('active');
    configPage.classList.remove('active');
    stopStatusUpdate();
    stopHeartbeatMonitor();
    document.getElementById('password').value = '';
}

// 显示主页面
function showMainPage() {
    loginPage.classList.remove('active');
    mainPage.classList.add('active');
    configPage.classList.remove('active');

    // 根据用户角色显示或隐藏配置按钮
    const configBtn = document.getElementById('config-btn');
    if (window.currentUserRole === 'admin') {
        configBtn.style.display = 'inline-block';
    } else {
        configBtn.style.display = 'none';
    }

    initSearchFeature(); // 初始化检索功能
    loadConnectionStatus();
    startStatusUpdate();
    startHeartbeatMonitor();
}

// 显示配置页面（仅管理员可访问）
async function showConfigPage() {
    // 检查管理员权限
    if (window.currentUserRole !== 'admin') {
        showMessage('权限不足：只有管理员可以访问配置页面', 'error');
        return;
    }

    mainPage.classList.remove('active');
    configPage.classList.add('active');
    await loadPlcConfigs();
    await loadSqlServerConfigs();
}

// 切换标签
function switchTab(tabId) {
    document.querySelectorAll('.tab-btn').forEach(btn => {
        btn.classList.toggle('active', btn.dataset.tab === tabId);
    });
    document.querySelectorAll('.tab-content').forEach(content => {
        content.classList.toggle('active', content.id === tabId);
    });
}

// 加载连接状态
async function loadConnectionStatus() {
    try {
        const status = await invoke('get_connection_status');
        renderConnectionStatus(status);
    } catch (error) {
        console.error('加载连接状态失败:', error);
    }
}

// 渲染连接状态
function renderConnectionStatus(status) {
    const grid = document.getElementById('status-grid');
    grid.innerHTML = '';

    // PLC状态卡片
    status.plc_statuses.forEach(([id, name, connectionStatus]) => {
        let statusType, statusText, errorMsg = '';

        if (typeof connectionStatus === 'object' && connectionStatus.Error) {
            statusType = 'error';
            statusText = '连接错误';
            errorMsg = connectionStatus.Error;
        } else if (connectionStatus === 'Connected') {
            statusType = 'connected';
            statusText = '已连接';
        } else {
            statusType = 'disconnected';
            statusText = '未连接';
        }

        const card = createStatusCard('PLC', id, name, statusType, statusText, errorMsg, 'plc');
        grid.appendChild(card);
    });

    // SQL Server状态卡片
    status.sqlserver_statuses.forEach(([id, name, connectionStatus]) => {
        let statusType, statusText, errorMsg = '';

        if (typeof connectionStatus === 'object' && connectionStatus.Error) {
            statusType = 'error';
            statusText = '连接错误';
            errorMsg = connectionStatus.Error;
        } else if (connectionStatus === 'Connected') {
            statusType = 'connected';
            statusText = '已连接';
        } else {
            statusType = 'disconnected';
            statusText = '未连接';
        }

        const card = createStatusCard('Database', id, name, statusType, statusText, errorMsg, 'sqlserver');
        grid.appendChild(card);
    });
}

// 创建状态卡片
function createStatusCard(type, id, name, statusType, statusText, errorMsg, category) {
    const card = document.createElement('div');
    card.className = `status-card ${statusType}`;
    card.setAttribute('data-plc-id', id);

    let errorHtml = '';
    if (errorMsg) {
        errorHtml = `<div class="error-detail">${errorMsg}</div>`;
    }

    card.innerHTML = `
        <h3>${type}: ${name}</h3>
        <div class="status-indicator">
            <div class="status-dot ${statusType}" id="status-dot-${id}"></div>
            <span>${statusText}</span>
        </div>
        ${errorHtml}
        <div class="actions">
            ${statusType === 'connected' ?
                `<button class="btn" onclick="${category === 'plc' ? 'disconnectPlc' : 'disconnectSqlServer'}(${id})">断开</button>` :
                `<button class="btn-primary" onclick="${category === 'plc' ? 'connectPlc' : 'connectSqlServer'}(${id})">连接</button>`
            }
        </div>
    `;
    return card;
}

// 连接PLC
async function connectPlc(id) {
    try {
        const result = await invoke('connect_plc', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();

        // 自动启动业务处理器（如果配置了业务类型）
        await autoStartBusinessHandler(id);
    } catch (error) {
        showMessage('连接失败: ' + error, 'error');
    }
}

// 断开PLC
async function disconnectPlc(id) {
    try {
        // 先停止业务处理器
        await stopBusinessHandler(id);

        const result = await invoke('disconnect_plc', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();
    } catch (error) {
        showMessage('断开失败: ' + error, 'error');
    }
}

// 连接SQL Server
async function connectSqlServer(id) {
    try {
        const result = await invoke('connect_sqlserver', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();

        // SQL Server连接成功后，检查是否有已连接的PLC需要启动业务处理器
        await startBusinessHandlersForConnectedPlcs(id);
    } catch (error) {
        showMessage('连接失败: ' + error, 'error');
    }
}

// 断开SQL Server
async function disconnectSqlServer(id) {
    try {
        const result = await invoke('disconnect_sqlserver', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();
    } catch (error) {
        showMessage('断开失败: ' + error, 'error');
    }
}

// 分页状态
window.monitorPagination = {
    currentPage: 1,
    pageSize: 20,
    totalCount: 0,
    totalPages: 0
};

// 当前选择的业务类型
window.currentBusinessType = 'Gluing';

// ============ TODO: 检索功能开关 (设置为 true 启用，false 禁用) ============
window.SEARCH_ENABLED = false;
// =====================================================================

// 检索条件
window.searchCriteria = {
    gluing: {
        startTime: null,
        endTime: null,
        barcode: null,
        result: null,
        uploadStatus: null
    },
    wiring: {
        startTime: null,
        endTime: null,
        barcode: null,
        pokayokaCode: null,
        uploadStatus: null
    }
};

// 业务类型切换事件处理
function onBusinessTypeChange() {
    const select = document.getElementById('business-type-select');
    window.currentBusinessType = select.value;

    // 切换表格显示
    const gluingTable = document.getElementById('gluing-data-table');
    const wiringTable = document.getElementById('wiring-data-table');

    if (window.currentBusinessType === 'Gluing') {
        gluingTable.style.display = 'table';
        wiringTable.style.display = 'none';
    } else {
        gluingTable.style.display = 'none';
        wiringTable.style.display = 'table';
    }

    // 切换检索表单显示
    if (window.SEARCH_ENABLED) {
        const gluingSearchForm = document.getElementById('gluing-search-form');
        const wiringSearchForm = document.getElementById('wiring-search-form');

        if (window.currentBusinessType === 'Gluing') {
            gluingSearchForm.style.display = 'block';
            wiringSearchForm.style.display = 'none';
        } else {
            gluingSearchForm.style.display = 'none';
            wiringSearchForm.style.display = 'block';
        }
    }

    // 重置分页并加载数据
    window.monitorPagination.currentPage = 1;
    loadMonitorData();
}

// PLC业务类型选择变化事件处理
function onPlcBusinessTypeChange() {
    const businessType = document.getElementById('plc-business-type').value;
    const wiringConfigSection = document.getElementById('wiring-config-section');
    const tagConfigSection = document.getElementById('tag-config-section');

    if (businessType === 'Gluing' || businessType === 'Wiring') {
        // 显示TAG配置区域
        tagConfigSection.style.display = 'block';
        // 加载固定的TAG模板
        loadFixedTagTemplates();
    } else {
        tagConfigSection.style.display = 'none';
        window.currentTags = [];
        renderTagTable([]);
    }

    if (businessType === 'Wiring') {
        wiringConfigSection.style.display = 'block';
        // 触发一次is_barcode_sender变化，更新字段显示
        onIsBarcodeSenderChange();
    } else {
        wiringConfigSection.style.display = 'none';
    }
}

// is_barcode_sender复选框变化事件处理
function onIsBarcodeSenderChange() {
    // 重新加载TAG模板（如果业务类型是布线）
    const businessType = document.getElementById('plc-business-type').value;
    if (businessType === 'Wiring') {
        loadFixedTagTemplates();
    }
}

// ==================== TAG配置管理 ====================

// 全局变量存储当前TAG配置
window.currentTags = [];

// 固定的TAG模板定义（只定义TAG名称，数据类型由用户选择）
const FIXED_TAG_TEMPLATES = {
    'Gluing': [
        { tag_name: 'signal', default_data_type: 'Bool', description: '信号' },
        { tag_name: 'barcode', default_data_type: 'String', description: '条码' },
        { tag_name: 'heavyGlue', default_data_type: 'Real', description: '胶重' },
        { tag_name: 'Result', default_data_type: 'Int', description: '结果' },
        { tag_name: 'Time', default_data_type: 'DTL', description: '时间' }
    ],
    'Wiring_Sender': [
        { tag_name: 'Time', default_data_type: 'DTL', description: '时间' },
        { tag_name: 'signal', default_data_type: 'Bool', description: '信号' },
        { tag_name: 'PokayokaCode', default_data_type: 'String', description: '防错码' },
        { tag_name: 'barcode', default_data_type: 'String', description: '条码' }
    ],
    'Wiring_Receiver': [
        { tag_name: 'PokayokaCode', default_data_type: 'String', description: '防错码' }
    ]
};

// 加载固定的TAG模板
function loadFixedTagTemplates() {
    const businessType = document.getElementById('plc-business-type').value;
    const isBarcodeSender = document.getElementById('plc-is-barcode-sender').checked;

    let templateKey;
    if (businessType === 'Gluing') {
        templateKey = 'Gluing';
    } else if (businessType === 'Wiring') {
        templateKey = isBarcodeSender ? 'Wiring_Sender' : 'Wiring_Receiver';
    } else {
        window.currentTags = [];
        renderTagTable([]);
        return;
    }

    const templates = FIXED_TAG_TEMPLATES[templateKey];

    // 如果已有配置，尝试保留地址信息和数据类型
    const existingTagsMap = new Map(window.currentTags.map(tag => [tag.tag_name, tag]));

    window.currentTags = templates.map((template, index) => {
        const existing = existingTagsMap.get(template.tag_name);
        const dataType = existing?.data_type || template.default_data_type;

        return {
            id: existing?.id || 0,
            plc_config_id: existing?.plc_config_id || 0,
            tag_name: template.tag_name,
            data_type: dataType,
            db_number: existing?.db_number || 0,
            start_address: existing?.start_address || 0,
            bit_offset: dataType === 'Bool' ? (existing?.bit_offset ?? 0) : null,
            max_length: (dataType === 'String' || dataType === 'StringGBK') ? (existing?.max_length || 50) : null,
            is_required: true,
            display_order: index,
            description: template.description
        };
    });

    renderTagTable(window.currentTags);
}

// 加载默认TAG模板（已废弃，保留以兼容）
async function loadDefaultTags() {
    loadFixedTagTemplates();
}

// 添加新TAG（已废弃，保留以兼容）
function addNewTag() {
    showMessage('当前业务使用固定的TAG配置，无需手动添加', 'info');
}

// 删除TAG（已废弃，保留以兼容）
function deleteTag() {
    showMessage('当前业务使用固定的TAG配置，无法删除', 'warning');
}

// 渲染TAG配置表格
function renderTagTable(tags) {
    const tbody = document.getElementById('tag-config-tbody');

    if (!tags || tags.length === 0) {
        tbody.innerHTML = `
            <tr>
                <td colspan="7" style="padding: 20px; text-align: center; color: #999; border: 1px solid #ddd;">
                    请选择业务类型以显示对应的TAG配置
                </td>
            </tr>
        `;
        return;
    }

    tbody.innerHTML = tags.map((tag, index) => `
        <tr data-tag-index="${index}">
            <td style="padding: 6px; border: 1px solid #ddd;">
                <strong>${tag.tag_name}</strong>
            </td>
            <td style="padding: 6px; border: 1px solid #ddd;">
                <select onchange="updateTagDataType(${index}, this.value)"
                        style="width: 100%; padding: 4px; border: 1px solid #ccc; border-radius: 3px; font-size: 12px;">
                    <option value="Bool" ${tag.data_type === 'Bool' ? 'selected' : ''}>Bool</option>
                    <option value="Int" ${tag.data_type === 'Int' ? 'selected' : ''}>Int (i16)</option>
                    <option value="Word" ${tag.data_type === 'Word' ? 'selected' : ''}>Word (u16)</option>
                    <option value="DInt" ${tag.data_type === 'DInt' ? 'selected' : ''}>DInt (i32)</option>
                    <option value="DWord" ${tag.data_type === 'DWord' ? 'selected' : ''}>DWord (u32)</option>
                    <option value="Real" ${tag.data_type === 'Real' ? 'selected' : ''}>Real (f32)</option>
                    <option value="String" ${tag.data_type === 'String' ? 'selected' : ''}>String</option>
                    <option value="StringGBK" ${tag.data_type === 'StringGBK' ? 'selected' : ''}>String (GBK)</option>
                    <option value="DTL" ${tag.data_type === 'DTL' ? 'selected' : ''}>DTL</option>
                </select>
            </td>
            <td style="padding: 6px; border: 1px solid #ddd;">
                <input type="number"
                       value="${tag.db_number || 0}"
                       onchange="updateTagField(${index}, 'db_number', parseInt(this.value))"
                       style="width: 100%; padding: 4px; border: 1px solid #ccc; border-radius: 3px;"
                       min="0">
            </td>
            <td style="padding: 6px; border: 1px solid #ddd;">
                <input type="number"
                       value="${tag.start_address || 0}"
                       onchange="updateTagField(${index}, 'start_address', parseInt(this.value))"
                       style="width: 100%; padding: 4px; border: 1px solid #ccc; border-radius: 3px;"
                       min="0">
            </td>
            <td style="padding: 6px; border: 1px solid #ddd;">
                <input type="number"
                       value="${tag.bit_offset !== null && tag.bit_offset !== undefined ? tag.bit_offset : ''}"
                       onchange="updateTagField(${index}, 'bit_offset', parseInt(this.value))"
                       style="width: 100%; padding: 4px; border: 1px solid #ccc; border-radius: 3px;"
                       min="0"
                       max="7"
                       ${tag.data_type !== 'Bool' ? 'disabled' : ''}
                       placeholder="${tag.data_type !== 'Bool' ? 'N/A' : '0-7'}">
            </td>
            <td style="padding: 6px; border: 1px solid #ddd;">
                <input type="number"
                       value="${tag.max_length || ''}"
                       onchange="updateTagField(${index}, 'max_length', parseInt(this.value))"
                       style="width: 100%; padding: 4px; border: 1px solid #ccc; border-radius: 3px;"
                       min="1"
                       ${!isStringType(tag.data_type) ? 'disabled' : ''}
                       placeholder="${!isStringType(tag.data_type) ? 'N/A' : '50'}">
            </td>
            <td style="padding: 6px; border: 1px solid #ddd; text-align: center;">
                <button onclick="readTagRealTimeValue(${index})"
                        style="padding: 4px 12px; background-color: #409EFF; color: white; border: none; border-radius: 3px; cursor: pointer; font-size: 12px;"
                        onmouseover="this.style.backgroundColor='#66b1ff'"
                        onmouseout="this.style.backgroundColor='#409EFF'">
                    获取实时值
                </button>
                <div id="tag-value-${index}" style="margin-top: 4px; font-size: 12px; color: #333; word-break: break-all;"></div>
            </td>
        </tr>
    `).join('');
}

// 获取数据类型显示名称
function getDataTypeDisplay(dataType) {
    const typeMap = {
        'Bool': 'Bool',
        'Int': 'Int (i16)',
        'Word': 'Word (u16)',
        'DInt': 'DInt (i32)',
        'DWord': 'DWord (u32)',
        'Real': 'Real (f32)',
        'String': 'String',
        'StringGBK': 'String (GBK)',
        'DTL': 'DTL'
    };
    return typeMap[dataType] || dataType;
}

// 判断是否为字符串类型
function isStringType(dataType) {
    return dataType === 'String' || dataType === 'StringGBK' || dataType === 'WString';
}

// 更新TAG字段
function updateTagField(index, field, value) {
    if (window.currentTags[index]) {
        window.currentTags[index][field] = value;
    }
}

// 更新TAG数据类型（需要重新渲染以更新字段可用性）
function updateTagDataType(index, value) {
    if (window.currentTags[index]) {
        window.currentTags[index].data_type = value;

        // 根据数据类型重置相关字段
        if (value === 'Bool') {
            if (window.currentTags[index].bit_offset === null) {
                window.currentTags[index].bit_offset = 0;
            }
            window.currentTags[index].max_length = null;
        } else if (isStringType(value)) {
            window.currentTags[index].bit_offset = null;
            if (!window.currentTags[index].max_length) {
                window.currentTags[index].max_length = 50;
            }
        } else {
            window.currentTags[index].bit_offset = null;
            window.currentTags[index].max_length = null;
        }

        renderTagTable(window.currentTags);
    }
}

// 读取TAG的实时值
async function readTagRealTimeValue(index) {
    const tag = window.currentTags[index];
    const valueDiv = document.getElementById(`tag-value-${index}`);

    if (!tag) {
        valueDiv.innerHTML = '<span style="color: #F56C6C;">错误: TAG不存在</span>';
        return;
    }

    // 获取当前编辑的PLC ID
    const plcId = parseInt(document.getElementById('plc-id').value);
    if (!plcId || plcId === 0) {
        valueDiv.innerHTML = '<span style="color: #F56C6C;">请先保存PLC配置</span>';
        return;
    }

    // 显示加载中
    valueDiv.innerHTML = '<span style="color: #909399;">读取中...</span>';

    try {
        const result = await invoke('read_tag_real_time_value', {
            plcId: plcId,
            tagConfig: {
                id: tag.id || 0,
                tag_name: tag.tag_name,
                data_type: tag.data_type,
                db_number: tag.db_number || 0,
                start_address: tag.start_address || 0,
                bit_offset: tag.bit_offset,
                max_length: tag.max_length,
                plc_config_id: plcId,
                is_required: tag.is_required || false,
                description: tag.description || '',
                display_order: tag.display_order || 0
            }
        });

        // 显示读取到的值
        valueDiv.innerHTML = `<strong style="color: #67C23A;">${result}</strong>`;
    } catch (error) {
        console.error('读取TAG实时值失败:', error);
        valueDiv.innerHTML = `<span style="color: #F56C6C;">错误: ${error}</span>`;
    }
}

// 保存TAG配置到数据库
async function saveTagConfigs(plcConfigId) {
    for (const tag of window.currentTags) {
        const tagToSave = {
            ...tag,
            plc_config_id: plcConfigId,
            // 确保Bool类型有bit_offset
            bit_offset: tag.data_type === 'Bool' ? (tag.bit_offset !== null ? tag.bit_offset : 0) : null,
            // 确保String类型有max_length
            max_length: isStringType(tag.data_type) ? (tag.max_length || 255) : null
        };

        try {
            await invoke('save_plc_tag', { tag: tagToSave });
        } catch (error) {
            console.error('保存TAG失败:', tag.tag_name, error);
            throw error;
        }
    }
}

// 加载PLC的TAG配置
async function loadTagsForPLC(plcConfigId) {
    // 清空当前TAG配置，防止保留之前PLC的id
    window.currentTags = [];

    if (!plcConfigId || plcConfigId <= 0) {
        // 新建PLC时，加载空的固定模板
        loadFixedTagTemplates();
        return;
    }

    try {
        // 从数据库加载已保存的TAG配置
        const savedTags = await invoke('get_plc_tags', { plcConfigId });

        // 先加载固定模板
        loadFixedTagTemplates();

        // 将数据库中的地址信息合并到固定模板中
        if (savedTags && savedTags.length > 0) {
            const savedTagsMap = new Map(savedTags.map(tag => [tag.tag_name, tag]));

            window.currentTags = window.currentTags.map(tag => {
                const saved = savedTagsMap.get(tag.tag_name);
                if (saved) {
                    return {
                        ...tag,
                        id: saved.id,
                        plc_config_id: saved.plc_config_id,
                        db_number: saved.db_number,
                        start_address: saved.start_address,
                        bit_offset: saved.bit_offset,
                        max_length: saved.max_length
                    };
                }
                return tag;
            });

            renderTagTable(window.currentTags);
        }
    } catch (error) {
        console.error('加载TAG配置失败:', error);
        // 出错时加载空的固定模板
        loadFixedTagTemplates();
    }
}


// 加载监控数据
async function loadMonitorData() {
    if (window.currentBusinessType === 'Gluing') {
        await loadGluingData();
    } else {
        await loadWiringData();
    }
}

// 加载涂胶业务监控数据
async function loadGluingData() {
    try {
        const { currentPage, pageSize } = window.monitorPagination;
        const offset = (currentPage - 1) * pageSize;

        // 获取检索条件
        const criteria = window.searchCriteria.gluing;
        const hasSearchCriteria = criteria.startTime || criteria.endTime || criteria.barcode ||
                                   criteria.result !== null || criteria.uploadStatus !== null;

        let totalCount, logs;

        if (hasSearchCriteria) {
            // 使用检索功能
            const uploadStatus = criteria.uploadStatus === 'true' ? true :
                                 criteria.uploadStatus === 'false' ? false : null;
            const result = criteria.result ? parseInt(criteria.result) : null;

            [totalCount, logs] = await Promise.all([
                invoke('search_gluing_logs_count', {
                    startTime: criteria.startTime || null,
                    endTime: criteria.endTime || null,
                    barcode: criteria.barcode || null,
                    result: result,
                    uploadStatus: uploadStatus
                }),
                invoke('search_gluing_logs', {
                    startTime: criteria.startTime || null,
                    endTime: criteria.endTime || null,
                    barcode: criteria.barcode || null,
                    result: result,
                    uploadStatus: uploadStatus,
                    limit: pageSize,
                    offset: offset
                })
            ]);
        } else {
            // 不使用检索，获取全部数据
            [totalCount, logs] = await Promise.all([
                invoke('get_gluing_logs_count'),
                invoke('get_gluing_logs', { limit: pageSize, offset: offset })
            ]);
        }

        // 更新分页信息
        window.monitorPagination.totalCount = totalCount;
        window.monitorPagination.totalPages = Math.ceil(totalCount / pageSize);

        const tbody = document.getElementById('gluing-data-tbody');

        if (!logs || logs.length === 0) {
            tbody.innerHTML = '<tr><td colspan="6" style="text-align: center; color: #999;">暂无数据</td></tr>';
            updatePaginationControls();
            return;
        }

        tbody.innerHTML = logs.map(log => {
            // 格式化结果显示
            let resultClass = '';
            let resultText = '';
            if (log.result === 1) {
                resultClass = 'result-ok';
                resultText = 'OK';
            } else if (log.result === 2) {
                resultClass = 'result-ng';
                resultText = 'NG';
            } else {
                resultClass = 'result-error';
                resultText = '异常';
            }

            const uploadStatusClass = log.success ? 'status-success' : 'status-failed';
            const uploadStatusText = log.success ? '成功' : '失败';

            return `
                <tr>
                    <td>${log.operation_time}</td>
                    <td>${log.dev_id}</td>
                    <td>${log.barcode}</td>
                    <td>${log.weight.toFixed(2)}</td>
                    <td><span class="${resultClass}">${resultText}</span></td>
                    <td><span class="${uploadStatusClass}">${uploadStatusText}</span></td>
                </tr>
            `;
        }).join('');

        updatePaginationControls();
    } catch (error) {
        console.error('加载涂胶监控数据失败:', error);
    }
}

// 加载布线业务监控数据
async function loadWiringData() {
    try {
        const { currentPage, pageSize } = window.monitorPagination;
        const offset = (currentPage - 1) * pageSize;

        // 获取检索条件
        const criteria = window.searchCriteria.wiring;
        const hasSearchCriteria = criteria.startTime || criteria.endTime || criteria.barcode ||
                                   criteria.pokayokaCode || criteria.uploadStatus !== null;

        let totalCount, logs;

        if (hasSearchCriteria) {
            // 使用检索功能
            const uploadStatus = criteria.uploadStatus === 'true' ? true :
                                 criteria.uploadStatus === 'false' ? false : null;

            [totalCount, logs] = await Promise.all([
                invoke('search_wiring_logs_count', {
                    startTime: criteria.startTime || null,
                    endTime: criteria.endTime || null,
                    barcode: criteria.barcode || null,
                    pokayokaCode: criteria.pokayokaCode || null,
                    uploadStatus: uploadStatus
                }),
                invoke('search_wiring_logs', {
                    startTime: criteria.startTime || null,
                    endTime: criteria.endTime || null,
                    barcode: criteria.barcode || null,
                    pokayokaCode: criteria.pokayokaCode || null,
                    uploadStatus: uploadStatus,
                    limit: pageSize,
                    offset: offset
                })
            ]);
        } else {
            // 不使用检索，获取全部数据
            [totalCount, logs] = await Promise.all([
                invoke('get_wiring_logs_count'),
                invoke('get_wiring_logs', { limit: pageSize, offset: offset })
            ]);
        }

        // 更新分页信息
        window.monitorPagination.totalCount = totalCount;
        window.monitorPagination.totalPages = Math.ceil(totalCount / pageSize);

        const tbody = document.getElementById('wiring-data-tbody');

        if (!logs || logs.length === 0) {
            tbody.innerHTML = '<tr><td colspan="5" style="text-align: center; color: #999;">暂无数据</td></tr>';
            updatePaginationControls();
            return;
        }

        tbody.innerHTML = logs.map(log => {
            return `
                <tr>
                    <td>${log.operation_time}</td>
                    <td>${log.dev_id}</td>
                    <td>${log.barcode}</td>
                    <td>${log.pokayoka_code}</td>
                    <td class="${log.success ? 'status-success' : 'status-failed'}">${log.success ? '成功' : '失败'}</td>
                </tr>
            `;
        }).join('');

        updatePaginationControls();
    } catch (error) {
        console.error('加载布线监控数据失败:', error);
    }
}

// 更新分页控制
function updatePaginationControls() {
    const { currentPage, totalPages, totalCount, pageSize } = window.monitorPagination;

    // 更新信息文本
    document.getElementById('pagination-info-text').textContent = `共 ${totalCount} 条`;
    document.getElementById('current-page-text').textContent = `第 ${currentPage} / ${totalPages || 1} 页`;

    // 更新按钮状态
    document.getElementById('first-page-btn').disabled = currentPage === 1;
    document.getElementById('prev-page-btn').disabled = currentPage === 1;
    document.getElementById('next-page-btn').disabled = currentPage >= totalPages || totalPages === 0;
    document.getElementById('last-page-btn').disabled = currentPage >= totalPages || totalPages === 0;
}

// 分页导航函数
function goToFirstPage() {
    window.monitorPagination.currentPage = 1;
    loadMonitorData();
}

function goToPrevPage() {
    if (window.monitorPagination.currentPage > 1) {
        window.monitorPagination.currentPage--;
        loadMonitorData();
    }
}

function goToNextPage() {
    if (window.monitorPagination.currentPage < window.monitorPagination.totalPages) {
        window.monitorPagination.currentPage++;
        loadMonitorData();
    }
}

function goToLastPage() {
    window.monitorPagination.currentPage = window.monitorPagination.totalPages;
    loadMonitorData();
}

// 页面大小变化处理
function onPageSizeChange() {
    const select = document.getElementById('page-size-select');
    window.monitorPagination.pageSize = parseInt(select.value);
    window.monitorPagination.currentPage = 1; // 重置到第一页
    loadMonitorData();
}

// 开始状态更新
function startStatusUpdate() {
    stopStatusUpdate();
    loadMonitorData(); // 立即加载一次监控数据
    statusUpdateTimer = setInterval(() => {
        loadConnectionStatus();
        loadMonitorData();
    }, 2000); // 每2秒更新
}

// 停止状态更新
function stopStatusUpdate() {
    if (statusUpdateTimer) {
        clearInterval(statusUpdateTimer);
        statusUpdateTimer = null;
    }
}

// 加载PLC配置
async function loadPlcConfigs() {
    try {
        const configs = await invoke('get_plc_configs');
        renderPlcConfigs(configs);

        // 根据用户角色显示或隐藏"添加PLC"按钮
        const addBtn = document.getElementById('add-plc-btn');
        if (window.currentUserRole === 'admin') {
            addBtn.style.display = 'inline-block';
        } else {
            addBtn.style.display = 'none';
        }
    } catch (error) {
        console.error('加载PLC配置失败:', error);
    }
}

// 渲染PLC配置
function renderPlcConfigs(configs) {
    const list = document.getElementById('plc-list');
    list.innerHTML = '';

    if (configs.length === 0) {
        list.innerHTML = '<p style="text-align: center; color: #999;">暂无配置</p>';
        return;
    }

    configs.forEach(config => {
        const item = document.createElement('div');
        item.className = 'config-item';

        // 业务类型显示
        let businessTypeText = '未配置';
        if (config.business_type === 'Gluing') {
            businessTypeText = '涂胶';
        } else if (config.business_type === 'Wiring') {
            businessTypeText = '布线';
            if (config.is_barcode_sender) {
                businessTypeText += ' (发送条码)';
            } else {
                businessTypeText += ' (接收防错码)';
            }
        }

        // 只有管理员可以编辑和删除
        const actionsHtml = window.currentUserRole === 'admin'
            ? `<div class="config-item-actions">
                <button class="btn" onclick="editPlcConfig(${config.id})">编辑</button>
                <button class="btn" onclick="deletePlcConfig(${config.id})">删除</button>
            </div>`
            : '';

        item.innerHTML = `
            <div class="config-item-info">
                <h3>${config.name}</h3>
                <p>IP: ${config.ip}</p>
                <p>Rack: ${config.rack}, Slot: ${config.slot}</p>
                <p>业务类型: ${businessTypeText}</p>
                <p>心跳: ${config.heartbeat_db > 0 ? `DB${config.heartbeat_db}.DBX${config.heartbeat_byte}.${config.heartbeat_bit}` : '未配置'}</p>
                <p>状态: ${config.enabled ? '启用' : '禁用'}</p>
            </div>
            ${actionsHtml}
        `;
        list.appendChild(item);
    });
}

// 编辑PLC配置
async function editPlcConfig(id) {
    try {
        const configs = await invoke('get_plc_configs');
        const config = configs.find(c => c.id === id);
        if (config) {
            showPlcDialog(config);
        }
    } catch (error) {
        showMessage('加载配置失败: ' + error, 'error');
    }
}

// 删除PLC配置
async function deletePlcConfig(id) {
    if (!showConfirm('确定要删除此配置吗？')) return;

    try {
        await invoke('delete_plc_config', { id });
        showMessage('删除成功', 'success');
        await loadPlcConfigs();
    } catch (error) {
        showMessage('删除失败: ' + error, 'error');
    }
}

// 测试PLC连接
async function testPlcConnection() {
    const config = {
        id: 0,
        name: 'test',
        ip: document.getElementById('plc-ip').value,
        rack: parseInt(document.getElementById('plc-rack').value),
        slot: parseInt(document.getElementById('plc-slot').value),
        enabled: true
    };

    if (!config.ip) {
        showMessage('请填写IP地址', 'warning');
        return;
    }

    try {
        const result = await invoke('test_plc_connection', { config });
        showMessage(result, 'success');
    } catch (error) {
        showMessage('测试失败: ' + error, 'error');
    }
}

// SQL Server配置相关函数（类似PLC配置）
async function loadSqlServerConfigs() {
    try {
        const configs = await invoke('get_sqlserver_configs');
        renderSqlServerConfigs(configs);

        // 根据用户角色显示或隐藏"添加数据库"按钮
        const addBtn = document.getElementById('add-sqlserver-btn');
        if (window.currentUserRole === 'admin') {
            addBtn.style.display = 'inline-block';
        } else {
            addBtn.style.display = 'none';
        }
    } catch (error) {
        console.error('加载SQL Server配置失败:', error);
    }
}

function renderSqlServerConfigs(configs) {
    const list = document.getElementById('sqlserver-list');
    list.innerHTML = '';

    if (configs.length === 0) {
        list.innerHTML = '<p style="text-align: center; color: #999;">暂无配置</p>';
        return;
    }

    configs.forEach(config => {
        const item = document.createElement('div');
        item.className = 'config-item';

        // 只有管理员可以编辑和删除
        const actionsHtml = window.currentUserRole === 'admin'
            ? `<div class="config-item-actions">
                <button class="btn" onclick="editSqlServerConfig(${config.id})">编辑</button>
                <button class="btn" onclick="deleteSqlServerConfig(${config.id})">删除</button>
            </div>`
            : '';

        item.innerHTML = `
            <div class="config-item-info">
                <h3>${config.name}</h3>
                <p>服务器: ${config.host}:${config.port}</p>
                <p>数据库: ${config.database}</p>
                <p>用户: ${config.username}</p>
                <p>状态: ${config.enabled ? '启用' : '禁用'}</p>
            </div>
            ${actionsHtml}
        `;
        list.appendChild(item);
    });
}

function showSqlServerDialog(config = null) {
    const dialog = document.getElementById('sqlserver-dialog');
    const title = document.getElementById('sqlserver-dialog-title');

    if (config) {
        title.textContent = '编辑SQL Server配置';
        document.getElementById('sqlserver-id').value = config.id;
        document.getElementById('sqlserver-name').value = config.name;
        document.getElementById('sqlserver-host').value = config.host;
        document.getElementById('sqlserver-port').value = config.port;
        document.getElementById('sqlserver-database').value = config.database;
        document.getElementById('sqlserver-username').value = config.username;
        document.getElementById('sqlserver-password').value = config.password;
        document.getElementById('sqlserver-enabled').checked = config.enabled;
    } else {
        title.textContent = '添加SQL Server配置';
        document.getElementById('sqlserver-id').value = '0';
        document.getElementById('sqlserver-name').value = '';
        document.getElementById('sqlserver-host').value = '';
        document.getElementById('sqlserver-port').value = '1433';
        document.getElementById('sqlserver-database').value = '';
        document.getElementById('sqlserver-username').value = '';
        document.getElementById('sqlserver-password').value = '';
        document.getElementById('sqlserver-enabled').checked = true;
    }

    dialog.classList.add('active');
}

async function editSqlServerConfig(id) {
    try {
        const configs = await invoke('get_sqlserver_configs');
        const config = configs.find(c => c.id === id);
        if (config) {
            showSqlServerDialog(config);
        }
    } catch (error) {
        showMessage('加载配置失败: ' + error, 'error');
    }
}

async function saveSqlServerConfig() {
    const config = {
        id: parseInt(document.getElementById('sqlserver-id').value),
        name: document.getElementById('sqlserver-name').value,
        host: document.getElementById('sqlserver-host').value,
        port: parseInt(document.getElementById('sqlserver-port').value),
        database: document.getElementById('sqlserver-database').value,
        username: document.getElementById('sqlserver-username').value,
        password: document.getElementById('sqlserver-password').value,
        enabled: document.getElementById('sqlserver-enabled').checked
    };

    if (!config.name || !config.host || !config.database) {
        showMessage('请填写必填字段', 'warning');
        return;
    }

    try {
        await invoke('save_sqlserver_config', { config });
        showMessage('保存成功', 'success');
        closeAllModals();
        await loadSqlServerConfigs();
    } catch (error) {
        showMessage('保存失败: ' + error, 'error');
    }
}

async function deleteSqlServerConfig(id) {
    if (!showConfirm('确定要删除此配置吗？')) return;

    try {
        await invoke('delete_sqlserver_config', { id });
        showMessage('删除成功', 'success');
        await loadSqlServerConfigs();
    } catch (error) {
        showMessage('删除失败: ' + error, 'error');
    }
}

async function testSqlServerConnection() {
    const config = {
        id: 0,
        name: 'test',
        host: document.getElementById('sqlserver-host').value,
        port: parseInt(document.getElementById('sqlserver-port').value),
        database: document.getElementById('sqlserver-database').value,
        username: document.getElementById('sqlserver-username').value,
        password: document.getElementById('sqlserver-password').value,
        enabled: true
    };

    if (!config.host || !config.database || !config.username) {
        showMessage('请填写必填字段', 'warning');
        return;
    }

    try {
        const result = await invoke('test_sqlserver_connection', { config });
        showMessage(result, 'success');
    } catch (error) {
        showMessage('测试失败: ' + error, 'error');
    }
}

// 修改密码
async function handleChangePassword() {
    const newPassword = document.getElementById('new-password').value;
    const confirmPassword = document.getElementById('confirm-password').value;
    const messageEl = document.getElementById('password-message');

    if (!newPassword || !confirmPassword) {
        messageEl.textContent = '请填写新密码';
        messageEl.className = 'message error';
        return;
    }

    if (newPassword !== confirmPassword) {
        messageEl.textContent = '两次输入的密码不一致';
        messageEl.className = 'message error';
        return;
    }

    try {
        const result = await invoke('change_password', {
            username: 'admin',
            newPassword: newPassword
        });
        messageEl.textContent = result;
        messageEl.className = 'message success';
        document.getElementById('new-password').value = '';
        document.getElementById('confirm-password').value = '';
    } catch (error) {
        messageEl.textContent = '修改失败: ' + error;
        messageEl.className = 'message error';
    }
}

// 关闭所有模态对话框
function closeAllModals() {
    document.querySelectorAll('.modal').forEach(modal => {
        modal.classList.remove('active');
    });
}

// 心跳监控相关功能

// 开始心跳监控
function startHeartbeatMonitor() {
    stopHeartbeatMonitor();

    // 每9秒翻转一次心跳
    heartbeatTimer = setInterval(async () => {
        await toggleAllHeartbeats();
    }, 9000);

    // 每3秒检查一次心跳超时
    heartbeatCheckTimer = setInterval(async () => {
        await checkHeartbeatTimeouts();
    }, 3000);
}

// 停止心跳监控
function stopHeartbeatMonitor() {
    if (heartbeatTimer) {
        clearInterval(heartbeatTimer);
        heartbeatTimer = null;
    }
    if (heartbeatCheckTimer) {
        clearInterval(heartbeatCheckTimer);
        heartbeatCheckTimer = null;
    }
}

// 翻转所有已连接PLC的心跳
async function toggleAllHeartbeats() {
    try {
        const status = await invoke('get_connection_status');

        for (const [id, name, connectionStatus] of status.plc_statuses) {
            if (connectionStatus === 'Connected') {
                try {
                    await invoke('toggle_heartbeat', { id });
                } catch (error) {
                    console.error(`PLC ${name} 心跳翻转失败:`, error);
                }
            }
        }
    } catch (error) {
        console.error('获取连接状态失败:', error);
    }
}

// 检查心跳超时
async function checkHeartbeatTimeouts() {
    try {
        const timeoutPlcs = await invoke('check_heartbeat_timeout');

        if (timeoutPlcs && timeoutPlcs.length > 0) {
            // 获取PLC配置以显示名称
            const configs = await invoke('get_plc_configs');

            for (const id of timeoutPlcs) {
                if (!disconnectedPlcs.has(id)) {
                    disconnectedPlcs.add(id);
                    const config = configs.find(c => c.id === id);
                    if (config) {
                        showDisconnectAlert(id, config.name);
                        startBlinkingLight(id);
                    }
                }
            }

            // 刷新连接状态显示
            await loadConnectionStatus();
        }
    } catch (error) {
        console.error('检查心跳超时失败:', error);
    }
}

// 显示断开连接警告弹窗
function showDisconnectAlert(plcId, plcName) {
    const dialog = document.getElementById('disconnect-alert-dialog');
    const alertList = document.getElementById('disconnect-alert-list');

    // 添加警告项
    const alertItem = document.createElement('div');
    alertItem.className = 'alert-item';
    alertItem.setAttribute('data-plc-id', plcId);
    alertItem.innerHTML = `
        <h3>PLC: ${plcName}</h3>
        <p>连接已断开，请检查网络连接和设备状态</p>
        <p style="font-size: 12px; color: #999;">时间: ${new Date().toLocaleString()}</p>
    `;

    alertList.appendChild(alertItem);
    dialog.classList.add('active');
}

// 关闭断开连接警告
function closeDisconnectAlert() {
    const dialog = document.getElementById('disconnect-alert-dialog');
    dialog.classList.remove('active');
    // 不清空disconnectedPlcs，保持红灯闪烁
}

// 开始闪烁红灯
function startBlinkingLight(plcId) {
    const dotElement = document.getElementById(`status-dot-${plcId}`);
    if (dotElement) {
        dotElement.classList.add('blinking');
    }
}

// 停止闪烁红灯
function stopBlinkingLight(plcId) {
    const dotElement = document.getElementById(`status-dot-${plcId}`);
    if (dotElement) {
        dotElement.classList.remove('blinking');
    }
    disconnectedPlcs.delete(plcId);
}

// 保存PLC配置时，更新心跳字段和TAG配置
async function savePlcConfig() {
    const businessType = document.getElementById('plc-business-type').value || null;

    const config = {
        id: parseInt(document.getElementById('plc-id').value),
        name: document.getElementById('plc-name').value,
        ip: document.getElementById('plc-ip').value,
        rack: parseInt(document.getElementById('plc-rack').value),
        slot: parseInt(document.getElementById('plc-slot').value),
        enabled: document.getElementById('plc-enabled').checked,
        heartbeat_db: parseInt(document.getElementById('plc-heartbeat-db').value),
        heartbeat_byte: parseInt(document.getElementById('plc-heartbeat-byte').value),
        heartbeat_bit: parseInt(document.getElementById('plc-heartbeat-bit').value),
        business_type: businessType
    };

    // 如果是布线业务，添加布线相关字段
    if (businessType === 'Wiring') {
        config.is_barcode_sender = document.getElementById('plc-is-barcode-sender').checked;
        config.wiring_timeout_seconds = parseInt(document.getElementById('plc-wiring-timeout').value);
        // 其他字段设置默认值（不再使用）
        config.wiring_db = 0;
        config.wiring_signal_byte = 0;
        config.wiring_signal_bit = 0;
        config.wiring_barcode_start = 0;
        config.wiring_barcode_len = 0;
        config.wiring_pokayoka_start = 0;
        config.wiring_pokayoka_len = 0;
        config.wiring_time_start = 0;
    } else {
        // 非布线业务，设置默认值
        config.is_barcode_sender = false;
        config.wiring_db = 0;
        config.wiring_signal_byte = 0;
        config.wiring_signal_bit = 0;
        config.wiring_barcode_start = 0;
        config.wiring_barcode_len = 0;
        config.wiring_pokayoka_start = 0;
        config.wiring_pokayoka_len = 0;
        config.wiring_time_start = 0;
        config.wiring_timeout_seconds = 300;
    }

    if (!config.name || !config.ip) {
        showMessage('请填写名称和IP地址', 'warning');
        return;
    }

    try {
        // 保存PLC配置
        const plcId = await invoke('save_plc_config', { config });

        // 如果有业务类型，保存TAG配置
        if (businessType === 'Gluing' || businessType === 'Wiring') {
            if (window.currentTags && window.currentTags.length > 0) {
                await saveTagConfigs(plcId);
            }
        }

        showMessage('保存成功', 'success');
        closeAllModals();
        await loadPlcConfigs();
    } catch (error) {
        showMessage('保存失败: ' + error, 'error');
        console.error(error);
    }
}

// 显示PLC配置对话框（更新以包含心跳字段）
async function showPlcDialog(config = null) {
    const dialog = document.getElementById('plc-dialog');
    const title = document.getElementById('plc-dialog-title');

    if (config) {
        title.textContent = '编辑PLC配置';
        document.getElementById('plc-id').value = config.id;
        document.getElementById('plc-name').value = config.name;
        document.getElementById('plc-ip').value = config.ip;
        document.getElementById('plc-rack').value = config.rack;
        document.getElementById('plc-slot').value = config.slot;
        document.getElementById('plc-enabled').checked = config.enabled;
        document.getElementById('plc-heartbeat-db').value = config.heartbeat_db || 0;
        document.getElementById('plc-heartbeat-byte').value = config.heartbeat_byte || 0;
        document.getElementById('plc-heartbeat-bit').value = config.heartbeat_bit || 0;
        document.getElementById('plc-business-type').value = config.business_type || '';

        // 加载布线业务配置
        if (config.business_type === 'Wiring') {
            document.getElementById('plc-is-barcode-sender').checked = config.is_barcode_sender || false;
            document.getElementById('plc-wiring-timeout').value = config.wiring_timeout_seconds || 300;
            document.getElementById('wiring-config-section').style.display = 'block';
        } else {
            document.getElementById('wiring-config-section').style.display = 'none';
        }

        // 加载TAG配置（如果有业务类型）
        if (config.business_type === 'Gluing' || config.business_type === 'Wiring') {
            document.getElementById('tag-config-section').style.display = 'block';
            // 先加载固定模板
            await loadTagsForPLC(config.id);
        } else {
            document.getElementById('tag-config-section').style.display = 'none';
            window.currentTags = [];
            renderTagTable([]);
        }
    } else {
        title.textContent = '添加PLC配置';
        document.getElementById('plc-id').value = '0';
        document.getElementById('plc-name').value = '';
        document.getElementById('plc-ip').value = '';
        document.getElementById('plc-rack').value = '0';
        document.getElementById('plc-slot').value = '1';
        document.getElementById('plc-enabled').checked = true;
        document.getElementById('plc-heartbeat-db').value = '0';
        document.getElementById('plc-heartbeat-byte').value = '0';
        document.getElementById('plc-heartbeat-bit').value = '0';
        document.getElementById('plc-business-type').value = '';
        document.getElementById('wiring-config-section').style.display = 'none';
        document.getElementById('tag-config-section').style.display = 'none';

        // 重置布线业务字段
        document.getElementById('plc-is-barcode-sender').checked = false;
        document.getElementById('plc-wiring-timeout').value = '300';

        // 重置TAG配置
        window.currentTags = [];
        renderTagTable([]);
    }

    dialog.classList.add('active');
}

// 暴露函数到全局作用域
window.closeDisconnectAlert = closeDisconnectAlert;
window.connectPlc = connectPlc;
window.disconnectPlc = disconnectPlc;
window.connectSqlServer = connectSqlServer;
window.disconnectSqlServer = disconnectSqlServer;
window.editPlcConfig = editPlcConfig;
window.deletePlcConfig = deletePlcConfig;
window.editSqlServerConfig = editSqlServerConfig;
window.deleteSqlServerConfig = deleteSqlServerConfig;
window.goToFirstPage = goToFirstPage;
window.goToPrevPage = goToPrevPage;
window.goToNextPage = goToNextPage;
window.goToLastPage = goToLastPage;
// TAG配置相关函数
window.updateTagField = updateTagField;
window.updateTagDataType = updateTagDataType;
window.readTagRealTimeValue = readTagRealTimeValue;

// ==================== 检索功能 ====================

// 执行检索
function performSearch() {
    if (window.currentBusinessType === 'Gluing') {
        // 获取涂胶检索条件
        const startTime = document.getElementById('gluing-start-time').value;
        const endTime = document.getElementById('gluing-end-time').value;
        const barcode = document.getElementById('gluing-barcode').value.trim();
        const result = document.getElementById('gluing-result').value;
        const uploadStatus = document.getElementById('gluing-upload-status').value;

        window.searchCriteria.gluing = {
            startTime: startTime || null,
            endTime: endTime || null,
            barcode: barcode || null,
            result: result || null,
            uploadStatus: uploadStatus || null
        };
    } else {
        // 获取布线检索条件
        const startTime = document.getElementById('wiring-start-time').value;
        const endTime = document.getElementById('wiring-end-time').value;
        const barcode = document.getElementById('wiring-barcode').value.trim();
        const pokayokaCode = document.getElementById('wiring-pokayoka').value.trim();
        const uploadStatus = document.getElementById('wiring-upload-status').value;

        window.searchCriteria.wiring = {
            startTime: startTime || null,
            endTime: endTime || null,
            barcode: barcode || null,
            pokayokaCode: pokayokaCode || null,
            uploadStatus: uploadStatus || null
        };
    }

    // 重置到第一页并加载数据
    window.monitorPagination.currentPage = 1;
    loadMonitorData();
}

// 重置检索
function resetSearch() {
    if (window.currentBusinessType === 'Gluing') {
        // 重置涂胶检索表单
        document.getElementById('gluing-start-time').value = '';
        document.getElementById('gluing-end-time').value = '';
        document.getElementById('gluing-barcode').value = '';
        document.getElementById('gluing-result').value = '';
        document.getElementById('gluing-upload-status').value = '';

        window.searchCriteria.gluing = {
            startTime: null,
            endTime: null,
            barcode: null,
            result: null,
            uploadStatus: null
        };
    } else {
        // 重置布线检索表单
        document.getElementById('wiring-start-time').value = '';
        document.getElementById('wiring-end-time').value = '';
        document.getElementById('wiring-barcode').value = '';
        document.getElementById('wiring-pokayoka').value = '';
        document.getElementById('wiring-upload-status').value = '';

        window.searchCriteria.wiring = {
            startTime: null,
            endTime: null,
            barcode: null,
            pokayokaCode: null,
            uploadStatus: null
        };
    }

    // 重置到第一页并加载数据
    window.monitorPagination.currentPage = 1;
    loadMonitorData();
}

// 暴露检索函数到全局作用域
window.performSearch = performSearch;
window.resetSearch = resetSearch;

// 初始化检索功能显示状态
function initSearchFeature() {
    const searchSection = document.getElementById('search-section');
    if (window.SEARCH_ENABLED) {
        searchSection.style.display = 'block';
        // 根据当前业务类型显示对应的检索表单
        if (window.currentBusinessType === 'Gluing') {
            document.getElementById('gluing-search-form').style.display = 'block';
            document.getElementById('wiring-search-form').style.display = 'none';
        } else {
            document.getElementById('gluing-search-form').style.display = 'none';
            document.getElementById('wiring-search-form').style.display = 'block';
        }
    } else {
        searchSection.style.display = 'none';
    }
}


// ==================== 业务处理器管理 ====================

// 为已连接的PLC启动业务处理器（当SQL Server连接后调用）
async function startBusinessHandlersForConnectedPlcs(sqlServerId) {
    try {
        // 获取所有PLC配置
        const plcConfigs = await invoke('get_plc_configs');

        // 获取连接状态
        const status = await invoke('get_connection_status');

        // 遍历所有配置了业务类型的PLC
        for (const plcConfig of plcConfigs) {
            if (!plcConfig.business_type) {
                continue; // 跳过没有配置业务类型的PLC
            }

            // 检查PLC是否已连接
            const plcStatus = status.plc_statuses.find(s => s[0] === plcConfig.id);
            if (!plcStatus || plcStatus[2] !== 'Connected') {
                continue; // 跳过未连接的PLC
            }

            // 启动业务处理器
            const handlerConfig = {
                id: plcConfig.id,
                name: `${plcConfig.name}-业务处理器`,
                plc_id: plcConfig.id,
                sqlserver_id: sqlServerId,
                poll_interval_ms: 1000
            };

            try {
                const result = await invoke('start_business_handler', { config: handlerConfig });
                console.log(`业务处理器已启动（SQL Server连接后）: ${result}`);
                showMessage(`业务处理器已启动: ${plcConfig.name}`, 'success');
            } catch (error) {
                console.error(`启动业务处理器失败: ${error}`);
            }
        }
    } catch (error) {
        console.error('启动业务处理器时出错:', error);
    }
}

// 自动启动业务处理器
async function autoStartBusinessHandler(plcId) {
    try {
        // 获取PLC配置
        const configs = await invoke('get_plc_configs');
        const plcConfig = configs.find(c => c.id === plcId);

        // 检查是否配置了业务类型
        if (!plcConfig || !plcConfig.business_type) {
            console.log(`PLC ${plcId} 未配置业务类型，跳过启动业务处理器`);
            return;
        }

        // 获取所有SQL Server配置，找到第一个启用的
        const sqlServerConfigs = await invoke('get_sqlserver_configs');
        const enabledSqlServer = sqlServerConfigs.find(c => c.enabled);

        if (!enabledSqlServer) {
            console.warn('没有启用的SQL Server配置，无法启动业务处理器');
            return;
        }

        // 检查SQL Server是否已连接
        const status = await invoke('get_connection_status');
        const sqlServerStatus = status.sqlserver_statuses.find(s => s[0] === enabledSqlServer.id);
        if (!sqlServerStatus || sqlServerStatus[2] !== 'Connected') {
            console.warn(`SQL Server ${enabledSqlServer.id} 未连接，无法启动业务处理器`);
            return;
        }

        // 启动业务处理器
        const handlerConfig = {
            id: plcId,  // 使用PLC ID作为处理器ID
            name: `${plcConfig.name}-业务处理器`,
            plc_id: plcId,
            sqlserver_id: enabledSqlServer.id,
            poll_interval_ms: 1000  // 1秒轮询一次
        };

        const result = await invoke('start_business_handler', { config: handlerConfig });
        console.log(`业务处理器已启动: ${result}`);
        showMessage(`业务处理器已启动: ${plcConfig.name}`, 'success');
    } catch (error) {
        console.error('启动业务处理器失败:', error);
        // 不显示错误消息给用户，因为这是自动操作
    }
}

// 停止业务处理器
async function stopBusinessHandler(plcId) {
    try {
        // 使用PLC ID作为处理器ID
        await invoke('stop_business_handler', { id: plcId });
        console.log(`业务处理器已停止: ${plcId}`);
    } catch (error) {
        // 忽略错误（可能处理器本来就没有运行）
        console.log(`停止业务处理器失败（可能未运行）: ${error}`);
    }
}
