// 等待 Tauri API 加载
let invoke;
let ElMessage;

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
            showMainPage();
        } else {
            showLoginPage();
        }
    } catch (error) {
        console.error('检查登录状态失败:', error);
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
    document.getElementById('password').value = '';
}

// 显示主页面
function showMainPage() {
    loginPage.classList.remove('active');
    mainPage.classList.add('active');
    configPage.classList.remove('active');
    loadConnectionStatus();
    startStatusUpdate();
}

// 显示配置页面
async function showConfigPage() {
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

    let errorHtml = '';
    if (errorMsg) {
        errorHtml = `<div class="error-detail">${errorMsg}</div>`;
    }

    card.innerHTML = `
        <h3>${type}: ${name}</h3>
        <div class="status-indicator">
            <div class="status-dot ${statusType}"></div>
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
    } catch (error) {
        showMessage('连接失败: ' + error, 'error');
    }
}

// 断开PLC
async function disconnectPlc(id) {
    try {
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

// 开始状态更新
function startStatusUpdate() {
    stopStatusUpdate();
    statusUpdateTimer = setInterval(loadConnectionStatus, 5000); // 每5秒更新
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
        item.innerHTML = `
            <div class="config-item-info">
                <h3>${config.name}</h3>
                <p>IP: ${config.ip}</p>
                <p>Rack: ${config.rack}, Slot: ${config.slot}</p>
                <p>状态: ${config.enabled ? '启用' : '禁用'}</p>
            </div>
            <div class="config-item-actions">
                <button class="btn" onclick="editPlcConfig(${config.id})">编辑</button>
                <button class="btn" onclick="deletePlcConfig(${config.id})">删除</button>
            </div>
        `;
        list.appendChild(item);
    });
}

// 显示PLC配置对话框
function showPlcDialog(config = null) {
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
    } else {
        title.textContent = '添加PLC配置';
        document.getElementById('plc-id').value = '0';
        document.getElementById('plc-name').value = '';
        document.getElementById('plc-ip').value = '';
        document.getElementById('plc-rack').value = '0';
        document.getElementById('plc-slot').value = '1';
        document.getElementById('plc-enabled').checked = true;
    }

    dialog.classList.add('active');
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

// 保存PLC配置
async function savePlcConfig() {
    const config = {
        id: parseInt(document.getElementById('plc-id').value),
        name: document.getElementById('plc-name').value,
        ip: document.getElementById('plc-ip').value,
        rack: parseInt(document.getElementById('plc-rack').value),
        slot: parseInt(document.getElementById('plc-slot').value),
        enabled: document.getElementById('plc-enabled').checked
    };

    if (!config.name || !config.ip) {
        showMessage('请填写名称和IP地址', 'warning');
        return;
    }

    try {
        await invoke('save_plc_config', { config });
        showMessage('保存成功', 'success');
        closeAllModals();
        await loadPlcConfigs();
    } catch (error) {
        showMessage('保存失败: ' + error, 'error');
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
        item.innerHTML = `
            <div class="config-item-info">
                <h3>${config.name}</h3>
                <p>服务器: ${config.host}:${config.port}</p>
                <p>数据库: ${config.database}</p>
                <p>用户: ${config.username}</p>
                <p>状态: ${config.enabled ? '启用' : '禁用'}</p>
            </div>
            <div class="config-item-actions">
                <button class="btn" onclick="editSqlServerConfig(${config.id})">编辑</button>
                <button class="btn" onclick="deleteSqlServerConfig(${config.id})">删除</button>
            </div>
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

// 暴露函数到全局作用域
window.connectPlc = connectPlc;
window.disconnectPlc = disconnectPlc;
window.connectSqlServer = connectSqlServer;
window.disconnectSqlServer = disconnectSqlServer;
window.editPlcConfig = editPlcConfig;
window.deletePlcConfig = deletePlcConfig;
window.editSqlServerConfig = editSqlServerConfig;
window.deleteSqlServerConfig = deleteSqlServerConfig;
