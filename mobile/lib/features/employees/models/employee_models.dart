class DepartmentItem {
  final String id;
  final String code;
  final String name;

  const DepartmentItem({
    required this.id,
    required this.code,
    required this.name,
  });

  factory DepartmentItem.fromJson(Map<String, dynamic> json) {
    return DepartmentItem(
      id: json['id'] as String,
      code: json['code'] as String,
      name: json['name'] as String,
    );
  }
}

class EmployeeDirectoryItem {
  final String id;
  final String employeeCode;
  final String fullName;
  final String email;
  final String? phone;
  final String? avatarUrl;
  final String jobTitle;
  final String departmentId;
  final String departmentName;
  final String officeName;
  final String employmentStatus;
  final bool isPresentToday;

  const EmployeeDirectoryItem({
    required this.id,
    required this.employeeCode,
    required this.fullName,
    required this.email,
    this.phone,
    this.avatarUrl,
    required this.jobTitle,
    required this.departmentId,
    required this.departmentName,
    required this.officeName,
    required this.employmentStatus,
    required this.isPresentToday,
  });

  String get initials {
    final parts = fullName.trim().split(RegExp(r'\s+'));
    if (parts.isEmpty) return '?';
    if (parts.length == 1) return parts.first[0].toUpperCase();
    return '${parts.first[0]}${parts.last[0]}'.toUpperCase();
  }

  factory EmployeeDirectoryItem.fromJson(Map<String, dynamic> json) {
    return EmployeeDirectoryItem(
      id: json['id'] as String,
      employeeCode: json['employee_code'] as String,
      fullName: json['full_name'] as String,
      email: json['email'] as String,
      phone: json['phone'] as String?,
      avatarUrl: json['avatar_url'] as String?,
      jobTitle: json['job_title'] as String,
      departmentId: json['department_id'] as String,
      departmentName: json['department_name'] as String,
      officeName: json['office_name'] as String,
      employmentStatus: json['employment_status'] as String,
      isPresentToday: json['is_present_today'] as bool? ?? false,
    );
  }
}

class EmployeePublicDetail {
  final String id;
  final String employeeCode;
  final String fullName;
  final String email;
  final String? phone;
  final String? avatarUrl;
  final String jobTitle;
  final String departmentName;
  final String officeName;
  final String officeAddress;
  final String? managerName;
  final String? managerJobTitle;
  final String employmentStatus;
  final String joinDate;
  final bool isPresentToday;

  const EmployeePublicDetail({
    required this.id,
    required this.employeeCode,
    required this.fullName,
    required this.email,
    this.phone,
    this.avatarUrl,
    required this.jobTitle,
    required this.departmentName,
    required this.officeName,
    required this.officeAddress,
    this.managerName,
    this.managerJobTitle,
    required this.employmentStatus,
    required this.joinDate,
    required this.isPresentToday,
  });

  factory EmployeePublicDetail.fromJson(Map<String, dynamic> json) {
    return EmployeePublicDetail(
      id: json['id'] as String,
      employeeCode: json['employee_code'] as String,
      fullName: json['full_name'] as String,
      email: json['email'] as String,
      phone: json['phone'] as String?,
      avatarUrl: json['avatar_url'] as String?,
      jobTitle: json['job_title'] as String,
      departmentName: json['department_name'] as String,
      officeName: json['office_name'] as String,
      officeAddress: json['office_address'] as String,
      managerName: json['manager_name'] as String?,
      managerJobTitle: json['manager_job_title'] as String?,
      employmentStatus: json['employment_status'] as String,
      joinDate: json['join_date'] as String,
      isPresentToday: json['is_present_today'] as bool? ?? false,
    );
  }
}
